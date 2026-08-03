//! # zavion-codec — canonical consensus serialization
//!
//! ## The one rule
//!
//! > **Exactly one byte string per value, and exactly one value per byte
//! > string.** A bijection, with no exceptions, forever.
//!
//! Everything in this crate exists to enforce that. It matters because
//! identity in a blockchain is defined by hashing the serialized form:
//!
//! ```text
//!   txid          = H( serialize(transaction) )
//!   block hash    = H( serialize(header)      )
//!   signature over  H( serialize(sighash_payload) )
//! ```
//!
//! If a value has two encodings, it has two identities, and every index, every
//! mempool, every "have I seen this?" check silently breaks. This is not
//! theoretical — transaction malleability of exactly this shape was the excuse
//! Mt. Gox gave for losing 850,000 BTC, and it is why Bitcoin needed segwit.
//!
//! ## Why not serde + bincode / protobuf / JSON?
//!
//! Because none of them promise a bijection, and two of them actively break it.
//!
//! | Format   | Why it is disqualified for consensus                          |
//! |----------|---------------------------------------------------------------|
//! | JSON     | Key order, whitespace, `1.0` vs `1`, unicode escapes, f64      |
//! | protobuf | Fields may be repeated/reordered; unknown fields are preserved |
//! | bincode  | Encoding is tied to Rust `enum` *declaration order* — adding a variant in the middle silently reinterprets old data |
//! | CBOR     | Multiple valid encodings for the same integer                  |
//!
//! The deeper objection is about *change control*. With a derive macro, the wire
//! format is an emergent property of your Rust type definitions, so reordering
//! two struct fields during a refactor is a hard fork that no reviewer will
//! notice. Here the format is written out by hand, one field at a time, in a
//! file whose diff a reviewer reads. That friction is the feature.
//!
//! serde is still used in Zavion — for RPC and config, where humans read the
//! output and nobody hashes it. Never for consensus.
//!
//! ## Layout of an encoded value
//!
//! ```text
//!   u8/u16/u32/u64  fixed width, LITTLE-endian
//!   U256            fixed 32 bytes, BIG-endian (it is always a hash or target)
//!   bool            one byte, 0x00 or 0x01 only
//!   Hash256         32 raw bytes
//!   Address         33 raw bytes: version || payload
//!   Amount          canonical LEB128 varint, cap-checked on decode
//!   bytes / string  varint(len) || raw
//!   Vec<T>          varint(count) || T, T, T...     (bounded on decode)
//! ```
//!
//! ## Reading order for this crate
//!
//! 1. [`varint`] — canonicity, and why non-minimal encodings are an attack.
//! 2. [`reader`] — bounds checking and [`Reader::checked_len`], the
//!    allocation-bomb defence.
//! 3. [`traits`] — [`Encode`], [`Decode`], and why there is no blanket
//!    `impl Decode for Vec<T>`.
//! 4. [`impls`] — the actual field-by-field encodings.

#![forbid(unsafe_code)]

pub mod error;
pub mod impls;
pub mod reader;
pub mod traits;
pub mod varint;

pub use error::{Error, Result};
pub use reader::Reader;
pub use traits::{decode_bytes, decode_vec, encode_bytes, encode_vec, Decode, Encode, VarInt};
pub use varint::{read_varint, varint_len, write_varint, MAX_VARINT_LEN};

/// Protocol limits used by decoders across the codebase.
///
/// Every one of these is a consensus rule. They live in one place so that a
/// reviewer can see the entire denial-of-service surface at a glance, and so
/// that changing one is an obvious, deliberate act.
pub mod limits {
    /// Maximum serialized size of a single block, in bytes (4 MiB).
    ///
    /// This is the master resource bound. Bitcoin's original 1 MB was chosen as
    /// an anti-spam stopgap and became a decade-long civil war; Zavion states
    /// the number in one place and treats changing it as the hard fork it is.
    pub const MAX_BLOCK_SIZE: usize = 4 * 1024 * 1024;

    /// Maximum serialized size of a single transaction (128 KiB).
    pub const MAX_TX_SIZE: usize = 128 * 1024;

    /// Maximum inputs or outputs in one transaction.
    pub const MAX_TX_IO: usize = 8192;

    /// A conservative lower bound on the serialized size of any transaction.
    ///
    /// The real floor is higher — a signature alone is 64 bytes, a public key
    /// 32, and two addresses 33 each — but this must be a bound that can never
    /// be violated, so it is deliberately pessimistic.
    pub const MIN_TX_SIZE: usize = 100;

    /// Maximum transactions in one block.
    ///
    /// DERIVED, not chosen. Two limits on the same resource must agree, and the
    /// only way to guarantee they agree is to compute one from the other. This
    /// is sized so that the byte limit always binds first: the count is a
    /// backstop against a decoder allocating for an implausible transaction
    /// count, never the rule that decides whether a block is valid.
    ///
    /// Writing it as a magic `40_000` is how you end up with a chain where the
    /// count limit silently became the real block-size rule.
    pub const MAX_TXS_PER_BLOCK: usize = MAX_BLOCK_SIZE / MIN_TX_SIZE;

    /// Maximum block headers in one P2P `headers` message.
    pub const MAX_HEADERS_PER_MSG: usize = 2000;

    /// Maximum peer addresses in one P2P `addr` message.
    pub const MAX_ADDRS_PER_MSG: usize = 1000;

    /// Maximum hashes in one `inv` / `getdata` message.
    pub const MAX_INV_ITEMS: usize = 50_000;
}

#[cfg(test)]
mod tests {
    use super::*;

    // These assertions are on constants *by design*. Clippy is right that they
    // are compile-time-decidable and wrong that this makes them pointless: the
    // whole purpose is to fail the build the moment somebody edits one of the
    // limits above into an inconsistent state.
    #[allow(clippy::assertions_on_constants)]
    #[test]
    fn limits_are_internally_consistent() {
        // A block must be able to hold at least one maximum-size transaction.
        assert!(limits::MAX_TX_SIZE < limits::MAX_BLOCK_SIZE);

        // The count limit must never be the binding constraint: even if every
        // transaction were the smallest one representable, the byte limit is
        // reached at or before the count limit.
        assert!(
            limits::MAX_TXS_PER_BLOCK * limits::MIN_TX_SIZE <= limits::MAX_BLOCK_SIZE,
            "MAX_TXS_PER_BLOCK must be a backstop, not the real block-size rule"
        );

        // ...and it must not be so tight that it bites before the byte limit
        // for realistically-sized transactions either.
        let realistic_tx = 200;
        assert!(
            limits::MAX_TXS_PER_BLOCK * realistic_tx > limits::MAX_BLOCK_SIZE,
            "count limit is tighter than the byte limit for realistic txs"
        );
    }

    #[test]
    fn crate_level_roundtrip_smoke() {
        use zavion_primitives::{Address, Amount, Hash256};

        // A tiny hand-rolled composite, encoded exactly the way real consensus
        // structs will be: field by field, in a fixed order.
        let addr = Address::from_pubkey_hash([1u8; 32]);
        let amount = Amount::from_zeps(123_456_789);
        let prev = Hash256::new([2u8; 32]);

        let mut buf = Vec::new();
        prev.encode(&mut buf).unwrap();
        addr.encode(&mut buf).unwrap();
        amount.encode(&mut buf).unwrap();
        VarInt(7).encode(&mut buf).unwrap();

        let mut r = Reader::new(&buf);
        assert_eq!(Hash256::decode(&mut r).unwrap(), prev);
        assert_eq!(Address::decode(&mut r).unwrap(), addr);
        assert_eq!(Amount::decode(&mut r).unwrap(), amount);
        assert_eq!(VarInt::decode(&mut r).unwrap(), VarInt(7));
        assert!(r.is_empty(), "encoding and decoding must agree exactly");
    }
}
