//! Canonical LEB128 variable-length integers.
//!
//! # Why varints
//!
//! Most integers in a blockchain are small: a transaction has 2 inputs, not
//! 2^64. A nonce is 7, not 2^64. Spending 8 bytes on every one of them is a
//! permanent, per-byte-forever tax on chain size. LEB128 spends 1 byte for
//! values under 128, 2 for values under 16384, and so on.
//!
//! ```text
//!   value 127        -> 0x7f                     (1 byte)
//!   value 128        -> 0x80 0x01                (2 bytes)
//!   value 300        -> 0xac 0x02                (2 bytes)
//!   value u64::MAX   -> ff ff ff ff ff ff ff ff ff 01   (10 bytes)
//!
//!   each byte:  [ continuation | 7 payload bits ]
//!                     bit 7        bits 0..6
//!   little-endian groups: the FIRST byte holds the LEAST significant 7 bits.
//! ```
//!
//! # Why "canonical" is a security property, not a style preference
//!
//! The number 1 can be written as `0x01`. It can *also* be written as
//! `0x81 0x00` — continuation bit set, then a zero group. Both decode to 1 under
//! a naive decoder. That is a disaster, because a transaction id is the hash of
//! its serialized bytes:
//!
//! ```text
//!   tx bytes A  ->  decodes to tx T  ->  txid = H(A)
//!   tx bytes B  ->  decodes to tx T  ->  txid = H(B)     A != B, so H(A) != H(B)
//! ```
//!
//! One logical transaction, two ids. An attacker takes your broadcast
//! transaction, re-encodes one varint non-minimally, and rebroadcasts. Both are
//! valid. Yours confirms under an id you never saw. Your wallet, watching for
//! the original txid, concludes the payment failed and retries — and you pay
//! twice. **This is transaction malleability**, and it is exactly what crippled
//! Mt. Gox and forced Bitcoin's segwit redesign.
//!
//! The fix is one rule, enforced on decode: *there must be exactly one valid
//! encoding of every value*. Reject the rest. Bitcoin's own `CompactSize` has
//! this rule; Ethereum's RLP has it; we have it here.

use crate::error::{Error, Result};
use crate::reader::Reader;

/// The longest legal encoding of a `u64`: ceil(64 / 7) = 10 bytes.
pub const MAX_VARINT_LEN: usize = 10;

/// Number of bytes `v` will occupy.
pub fn varint_len(v: u64) -> usize {
    let mut n = 1;
    let mut v = v >> 7;
    while v != 0 {
        n += 1;
        v >>= 7;
    }
    n
}

/// Append the canonical encoding of `v` to `out`.
pub fn write_varint(v: u64, out: &mut impl std::io::Write) -> Result<()> {
    let mut v = v;
    loop {
        let mut byte = (v & 0x7f) as u8;
        v >>= 7;
        if v != 0 {
            byte |= 0x80; // more groups follow
        }
        out.write_all(&[byte])?;
        if v == 0 {
            return Ok(());
        }
    }
}

/// Read a canonical varint, rejecting every non-minimal spelling.
pub fn read_varint(r: &mut Reader<'_>) -> Result<u64> {
    let mut result: u64 = 0;
    let mut shift: u32 = 0;

    for i in 0..MAX_VARINT_LEN {
        let byte = r.read_u8()?;
        let payload = (byte & 0x7f) as u64;

        // Guard the shift BEFORE performing it. At shift == 63 only a single
        // bit of payload can still fit; anything larger overflows u64.
        if shift >= 64 || (shift == 63 && payload > 1) {
            return Err(Error::VarIntOverflow);
        }
        result |= payload << shift;

        if byte & 0x80 == 0 {
            // CANONICITY: a multi-byte encoding whose final group is zero is
            // strictly longer than necessary. `0x81 0x00` and `0x01` both mean
            // 1; only the short one is legal.
            if i > 0 && byte == 0 {
                return Err(Error::NonCanonicalVarInt);
            }
            return Ok(result);
        }
        shift += 7;
    }

    Err(Error::VarIntTooLong)
}

#[cfg(test)]
mod tests {
    use super::*;

    fn enc(v: u64) -> Vec<u8> {
        let mut out = Vec::new();
        write_varint(v, &mut out).unwrap();
        out
    }

    fn dec(bytes: &[u8]) -> Result<u64> {
        let mut r = Reader::new(bytes);
        read_varint(&mut r)
    }

    #[test]
    fn known_encodings() {
        assert_eq!(enc(0), vec![0x00]);
        assert_eq!(enc(1), vec![0x01]);
        assert_eq!(enc(127), vec![0x7f]);
        assert_eq!(enc(128), vec![0x80, 0x01]);
        assert_eq!(enc(300), vec![0xac, 0x02]);
        assert_eq!(enc(16383), vec![0xff, 0x7f]);
        assert_eq!(enc(16384), vec![0x80, 0x80, 0x01]);
        assert_eq!(
            enc(u64::MAX),
            vec![0xff, 0xff, 0xff, 0xff, 0xff, 0xff, 0xff, 0xff, 0xff, 0x01]
        );
    }

    #[test]
    fn roundtrip_boundaries() {
        let mut cases = vec![0u64, 1, 2, 126, 127, 128, 129, u64::MAX, u64::MAX - 1];
        // Every 7-bit group boundary, from both sides.
        for k in 1..10u32 {
            let b = 1u64 << (7 * k);
            cases.push(b - 1);
            cases.push(b);
            cases.push(b + 1);
        }
        for v in cases {
            let e = enc(v);
            assert_eq!(dec(&e).unwrap(), v, "roundtrip {v}");
            assert_eq!(e.len(), varint_len(v), "varint_len wrong for {v}");
        }
    }

    #[test]
    fn encoded_length_grows_at_the_right_places() {
        assert_eq!(varint_len(0), 1);
        assert_eq!(varint_len(127), 1);
        assert_eq!(varint_len(128), 2);
        assert_eq!(varint_len(16383), 2);
        assert_eq!(varint_len(16384), 3);
        assert_eq!(varint_len(u64::MAX), 10);
    }

    #[test]
    fn rejects_non_minimal_encodings() {
        // 1 spelled the long way, at every length up to the maximum.
        assert!(matches!(dec(&[0x81, 0x00]), Err(Error::NonCanonicalVarInt)));
        assert!(matches!(
            dec(&[0x81, 0x80, 0x00]),
            Err(Error::NonCanonicalVarInt)
        ));
        // 0 spelled the long way.
        assert!(matches!(dec(&[0x80, 0x00]), Err(Error::NonCanonicalVarInt)));
        // ...but a genuine single zero is fine.
        assert_eq!(dec(&[0x00]).unwrap(), 0);
    }

    #[test]
    fn rejects_overflow() {
        // 10 bytes whose final group carries more than the 1 remaining bit.
        assert!(matches!(
            dec(&[0xff, 0xff, 0xff, 0xff, 0xff, 0xff, 0xff, 0xff, 0xff, 0x02]),
            Err(Error::VarIntOverflow)
        ));
        // 11 continuation bytes: too long regardless of value.
        assert!(matches!(
            dec(&[0x80; 11]),
            Err(Error::VarIntTooLong) | Err(Error::VarIntOverflow)
        ));
    }

    #[test]
    fn rejects_truncated_input() {
        assert!(matches!(dec(&[0x80]), Err(Error::UnexpectedEof { .. })));
        assert!(matches!(dec(&[]), Err(Error::UnexpectedEof { .. })));
    }

    #[test]
    fn every_value_has_exactly_one_encoding() {
        // The malleability-resistance property, stated as a test: re-encoding a
        // successfully decoded varint must reproduce the original bytes exactly.
        // Sweep a wide range of shapes, including all 1- and 2-byte encodings.
        for v in (0u64..70_000).chain((0..64).map(|k| 1u64 << k)) {
            let e = enc(v);
            let mut r = Reader::new(&e);
            let d = read_varint(&mut r).unwrap();
            assert_eq!(d, v);
            assert!(r.is_empty(), "decoder consumed the wrong number of bytes");
            assert_eq!(enc(d), e, "re-encoding differs for {v}");
        }
    }

    #[test]
    fn exhaustive_two_byte_space_is_either_canonical_or_rejected() {
        // Brute-force every 2-byte string. Each must EITHER decode to a value
        // whose canonical encoding is those same 2 bytes, OR be rejected.
        // Nothing may decode to a value that re-encodes differently.
        let mut accepted = 0u32;
        for a in 0u16..=255 {
            for b in 0u16..=255 {
                let bytes = [a as u8, b as u8];
                let mut r = Reader::new(&bytes);
                if let Ok(v) = read_varint(&mut r) {
                    if r.is_empty() {
                        assert_eq!(
                            enc(v),
                            bytes.to_vec(),
                            "non-canonical accepted: {bytes:02x?}"
                        );
                        accepted += 1;
                    }
                }
            }
        }
        // 2-byte canonical encodings cover 128..=16383 exactly.
        assert_eq!(accepted, 16384 - 128);
    }
}
