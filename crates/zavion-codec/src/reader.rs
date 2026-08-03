//! A bounds-checked cursor over a byte slice.
//!
//! # Why not `std::io::Cursor` or `&mut &[u8]`?
//!
//! Two reasons, both about safety against hostile input:
//!
//! 1. **Zero-copy with explicit lifetimes.** `read_bytes` hands back a `&'a [u8]`
//!    borrowed from the original buffer, not a fresh `Vec`. Decoding a 4 MB
//!    block should not allocate once per field.
//! 2. **Every read is length-checked, and the check comes first.** There is no
//!    method on this type that can panic. That matters because this is the code
//!    that touches the first bytes an anonymous peer sends us. A panic here is a
//!    remote crash — one malformed packet takes the node down, and a node that
//!    is down is a node that is not validating.

use crate::error::{Error, Result};

/// A read cursor over borrowed bytes.
#[derive(Debug, Clone)]
pub struct Reader<'a> {
    buf: &'a [u8],
    pos: usize,
}

impl<'a> Reader<'a> {
    #[inline]
    pub fn new(buf: &'a [u8]) -> Self {
        Reader { buf, pos: 0 }
    }

    /// Bytes consumed so far.
    #[inline]
    pub fn position(&self) -> usize {
        self.pos
    }

    /// Bytes left to read.
    #[inline]
    pub fn remaining(&self) -> usize {
        // `pos` never exceeds `buf.len()` — every advance is checked first.
        self.buf.len() - self.pos
    }

    #[inline]
    pub fn is_empty(&self) -> bool {
        self.remaining() == 0
    }

    /// The unread tail, without consuming it.
    #[inline]
    pub fn peek_rest(&self) -> &'a [u8] {
        &self.buf[self.pos..]
    }

    /// Borrow the next `n` bytes and advance.
    pub fn read_bytes(&mut self, n: usize) -> Result<&'a [u8]> {
        if n > self.remaining() {
            return Err(Error::UnexpectedEof {
                needed: n,
                available: self.remaining(),
            });
        }
        let out = &self.buf[self.pos..self.pos + n];
        self.pos += n;
        Ok(out)
    }

    /// Read exactly `N` bytes into a fixed-size array.
    pub fn read_array<const N: usize>(&mut self) -> Result<[u8; N]> {
        let s = self.read_bytes(N)?;
        let mut out = [0u8; N];
        out.copy_from_slice(s);
        Ok(out)
    }

    #[inline]
    pub fn read_u8(&mut self) -> Result<u8> {
        Ok(self.read_array::<1>()?[0])
    }

    /// Little-endian, because every CPU we will ever run on is little-endian,
    /// which makes this a plain memory read. Bitcoin made the same choice.
    #[inline]
    pub fn read_u16(&mut self) -> Result<u16> {
        Ok(u16::from_le_bytes(self.read_array::<2>()?))
    }

    #[inline]
    pub fn read_u32(&mut self) -> Result<u32> {
        Ok(u32::from_le_bytes(self.read_array::<4>()?))
    }

    #[inline]
    pub fn read_u64(&mut self) -> Result<u64> {
        Ok(u64::from_le_bytes(self.read_array::<8>()?))
    }

    /// Canonical bool. Anything other than 0 or 1 is a protocol violation —
    /// accepting `0x02` as `true` would give `true` 255 spellings and reopen
    /// the malleability hole that [`crate::varint`] closes.
    pub fn read_bool(&mut self) -> Result<bool> {
        match self.read_u8()? {
            0 => Ok(false),
            1 => Ok(true),
            other => Err(Error::InvalidBool(other)),
        }
    }

    /// Guard against a hostile length prefix.
    ///
    /// SECURITY — this is the single most important function in the crate.
    /// The classic remote-OOM bug is:
    ///
    /// ```ignore
    /// let n = read_varint(r)?;              // attacker sends 0xffffffffffffffff
    /// let mut v = Vec::with_capacity(n);    // node tries to allocate 18 exabytes
    /// ```
    ///
    /// Ten bytes on the wire, one dead node. CVE-2018-17144 and a long list of
    /// P2P bugs in other projects are variations on this. Two defences, both
    /// applied here:
    ///
    /// * a hard protocol `limit` on how many elements are ever legal, and
    /// * a plausibility check: `n` elements need at least `n * min_size` bytes,
    ///   and we can see exactly how many bytes are actually left.
    ///
    /// Never allocate on the strength of a number an attacker chose.
    pub fn checked_len(&self, declared: u64, limit: usize, min_elem_size: usize) -> Result<usize> {
        let declared_usize = usize::try_from(declared).map_err(|_| Error::LimitExceeded {
            limit,
            got: usize::MAX,
        })?;
        if declared_usize > limit {
            return Err(Error::LimitExceeded {
                limit,
                got: declared_usize,
            });
        }
        let needed = declared_usize.saturating_mul(min_elem_size.max(1));
        if needed > self.remaining() {
            return Err(Error::ImplausibleLength {
                declared: declared_usize,
                remaining: self.remaining(),
            });
        }
        Ok(declared_usize)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn reads_advance_and_bound_check() {
        let data = [1u8, 2, 3, 4, 5, 6, 7, 8, 9];
        let mut r = Reader::new(&data);
        assert_eq!(r.remaining(), 9);
        assert_eq!(r.read_u8().unwrap(), 1);
        assert_eq!(r.position(), 1);
        assert_eq!(r.read_u16().unwrap(), u16::from_le_bytes([2, 3]));
        assert_eq!(r.read_u32().unwrap(), u32::from_le_bytes([4, 5, 6, 7]));
        assert_eq!(r.remaining(), 2);
        // Only 2 bytes left, asking for 8 must error rather than panic.
        assert!(matches!(
            r.read_u64(),
            Err(Error::UnexpectedEof {
                needed: 8,
                available: 2
            })
        ));
        // A failed read must not have advanced the cursor.
        assert_eq!(r.remaining(), 2);
    }

    #[test]
    fn empty_reader_never_panics() {
        let mut r = Reader::new(&[]);
        assert!(r.read_u8().is_err());
        assert!(r.read_u64().is_err());
        assert!(r.read_bytes(1).is_err());
        assert!(r.read_array::<32>().is_err());
        assert!(r.is_empty());
        assert_eq!(r.peek_rest(), &[] as &[u8]);
    }

    #[test]
    fn bool_is_canonical() {
        assert!(!Reader::new(&[0]).read_bool().unwrap());
        assert!(Reader::new(&[1]).read_bool().unwrap());
        for b in 2u8..=255 {
            assert!(matches!(
                Reader::new(&[b]).read_bool(),
                Err(Error::InvalidBool(_))
            ));
        }
    }

    #[test]
    fn checked_len_blocks_allocation_bombs() {
        let data = [0u8; 16];
        let r = Reader::new(&data);

        // A wildly oversized declared length is rejected on the limit.
        assert!(matches!(
            r.checked_len(u64::MAX, 1_000_000, 1),
            Err(Error::LimitExceeded { .. })
        ));

        // Within the limit, but there are not enough bytes left to hold them.
        assert!(matches!(
            r.checked_len(1000, 1_000_000, 32),
            Err(Error::ImplausibleLength { .. })
        ));

        // 16 one-byte elements exactly fills the buffer: fine.
        assert_eq!(r.checked_len(16, 1_000_000, 1).unwrap(), 16);
        // 17 does not.
        assert!(r.checked_len(17, 1_000_000, 1).is_err());
    }

    #[test]
    fn checked_len_handles_zero_min_size() {
        let data = [0u8; 4];
        let r = Reader::new(&data);
        // min_elem_size 0 is clamped to 1, so this stays bounded.
        assert!(r.checked_len(5, 1_000_000, 0).is_err());
        assert_eq!(r.checked_len(4, 1_000_000, 0).unwrap(), 4);
    }

    #[test]
    fn read_bytes_is_zero_copy() {
        let data = [9u8; 64];
        let mut r = Reader::new(&data);
        let s = r.read_bytes(32).unwrap();
        // The returned slice points into the original buffer.
        assert!(std::ptr::eq(s.as_ptr(), data.as_ptr()));
    }
}
