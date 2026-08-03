//! The `Encode` / `Decode` traits and the collection helpers.

use std::io::Write;

use crate::error::{Error, Result};
use crate::reader::Reader;
use crate::varint::{read_varint, varint_len, write_varint};

/// Serialize to the canonical consensus encoding.
pub trait Encode {
    fn encode<W: Write>(&self, w: &mut W) -> Result<()>;

    /// Byte length of the encoding, without allocating it.
    ///
    /// Used for fee-per-byte computation and block-size accounting, both of
    /// which run on every transaction in the mempool — allocating a `Vec` just
    /// to call `.len()` would be a real cost.
    fn encoded_len(&self) -> usize {
        let mut c = CountingWriter(0);
        // Writing to a counter cannot fail.
        self.encode(&mut c).expect("counting writer is infallible");
        c.0
    }

    fn to_vec(&self) -> Vec<u8> {
        let mut v = Vec::with_capacity(self.encoded_len());
        self.encode(&mut v).expect("writing to a Vec is infallible");
        v
    }
}

/// Parse from the canonical consensus encoding.
pub trait Decode: Sized {
    fn decode(r: &mut Reader<'_>) -> Result<Self>;

    /// Decode a value that must occupy the **entire** input.
    ///
    /// SECURITY — the trailing-bytes check is not pedantry. A transaction id is
    /// `hash(serialized_tx)`. If `[valid_tx_bytes | junk]` decoded successfully
    /// while ignoring the junk, an attacker could append a byte to your
    /// broadcast transaction and produce a second, equally valid encoding of the
    /// same logical transaction under a different id. That is the same
    /// malleability attack the canonical-varint rule blocks, arriving by a
    /// different door. Anything that arrives as a discrete message — a
    /// transaction, a block, a P2P frame — must be decoded with this method.
    fn from_bytes(bytes: &[u8]) -> Result<Self> {
        let mut r = Reader::new(bytes);
        let value = Self::decode(&mut r)?;
        if !r.is_empty() {
            return Err(Error::TrailingBytes {
                trailing: r.remaining(),
            });
        }
        Ok(value)
    }
}

/// A `Write` sink that counts bytes and stores nothing.
struct CountingWriter(usize);

impl Write for CountingWriter {
    fn write(&mut self, buf: &[u8]) -> std::io::Result<usize> {
        self.0 += buf.len();
        Ok(buf.len())
    }
    fn flush(&mut self) -> std::io::Result<()> {
        Ok(())
    }
}

/// Explicit varint wrapper.
///
/// Field encodings should say out loud whether an integer is fixed-width or
/// variable-width, because changing that silently is a consensus fork. Writing
/// `VarInt(self.nonce).encode(w)?` documents the choice at the call site.
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash, Default)]
pub struct VarInt(pub u64);

impl Encode for VarInt {
    fn encode<W: Write>(&self, w: &mut W) -> Result<()> {
        write_varint(self.0, w)
    }
    fn encoded_len(&self) -> usize {
        varint_len(self.0)
    }
}

impl Decode for VarInt {
    fn decode(r: &mut Reader<'_>) -> Result<Self> {
        Ok(VarInt(read_varint(r)?))
    }
}

// ---------------------------------------------------------------------------
// Length-prefixed byte strings and collections
// ---------------------------------------------------------------------------

/// Write `varint(len) || raw bytes`.
pub fn encode_bytes<W: Write>(bytes: &[u8], w: &mut W) -> Result<()> {
    write_varint(bytes.len() as u64, w)?;
    w.write_all(bytes)?;
    Ok(())
}

/// Read `varint(len) || raw bytes`, bounded by `max`.
///
/// Zero-copy: the returned slice borrows the input buffer.
pub fn decode_bytes<'a>(r: &mut Reader<'a>, max: usize) -> Result<&'a [u8]> {
    let declared = read_varint(r)?;
    // A byte is a byte: min element size 1.
    let n = r.checked_len(declared, max, 1)?;
    r.read_bytes(n)
}

/// Write `varint(count) || each element`.
pub fn encode_vec<T: Encode, W: Write>(items: &[T], w: &mut W) -> Result<()> {
    write_varint(items.len() as u64, w)?;
    for item in items {
        item.encode(w)?;
    }
    Ok(())
}

/// Read `varint(count) || each element`.
///
/// `max` is the protocol limit on element count; `min_elem_size` is the smallest
/// number of bytes one element can possibly occupy, used for the plausibility
/// check in [`Reader::checked_len`]. Both are required arguments on purpose —
/// there is deliberately **no** blanket `impl Decode for Vec<T>`, because such
/// an impl would have no way to express a bound and would silently become an
/// allocation bomb the first time somebody used it on network data.
pub fn decode_vec<T: Decode>(
    r: &mut Reader<'_>,
    max: usize,
    min_elem_size: usize,
) -> Result<Vec<T>> {
    let declared = read_varint(r)?;
    let n = r.checked_len(declared, max, min_elem_size)?;
    // Defence in depth: even after the checks, cap the up-front allocation and
    // let the Vec grow naturally. `n` came from the wire.
    let mut out = Vec::with_capacity(n.min(4096));
    for _ in 0..n {
        out.push(T::decode(r)?);
    }
    Ok(out)
}

impl<T: Encode> Encode for Vec<T> {
    fn encode<W: Write>(&self, w: &mut W) -> Result<()> {
        encode_vec(self, w)
    }
}

impl<T: Encode> Encode for &[T] {
    fn encode<W: Write>(&self, w: &mut W) -> Result<()> {
        encode_vec(self, w)
    }
}
