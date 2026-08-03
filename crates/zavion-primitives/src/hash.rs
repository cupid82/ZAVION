//! `Hash256` — a 32-byte digest.
//!
//! # Why a newtype instead of `[u8; 32]`?
//!
//! A blockchain is drowning in 32-byte arrays: block hashes, transaction ids,
//! merkle roots, state roots, public keys, addresses, nonces. If they are all
//! `[u8; 32]` then the type system will happily let you pass a public key where
//! a block hash was expected. That class of bug is *silent* and *consensus
//! critical*. A newtype turns it into a compile error for free.
//!
//! # Byte order — an explicit, deliberate decision
//!
//! Bitcoin famously *displays* hashes byte-reversed relative to how it hashes
//! and serialises them. `0000...abc` in a block explorer is `cba...0000` on the
//! wire. That decision has caused twenty years of off-by-one-endianness bugs in
//! every third-party Bitcoin library ever written.
//!
//! **Zavion displays hashes in natural (big-endian / on-wire) order.** What you
//! see in a log is exactly the byte sequence that was hashed. There is one
//! representation and it never flips.

use core::fmt;
use core::str::FromStr;

use serde::{Deserialize, Deserializer, Serialize, Serializer};

use crate::error::{hex_err, Error, Result};

/// A 32-byte cryptographic digest, in natural (on-wire) byte order.
#[derive(Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash, Default)]
pub struct Hash256([u8; 32]);

impl Hash256 {
    /// Length in bytes. 32 bytes = 256 bits => 128-bit collision resistance
    /// under the birthday bound, which is the modern security floor.
    pub const LEN: usize = 32;

    /// The all-zero hash. Used as the `prev_block_hash` of the genesis block
    /// and as a "null" sentinel. It is *not* a valid hash of any known preimage
    /// (finding one would break SHA-256's preimage resistance).
    pub const ZERO: Hash256 = Hash256([0u8; 32]);

    /// The all-ones hash — the largest possible `Hash256`. Handy as the initial
    /// "best target" when searching for a minimum.
    pub const MAX: Hash256 = Hash256([0xffu8; 32]);

    #[inline]
    pub const fn new(bytes: [u8; 32]) -> Self {
        Hash256(bytes)
    }

    #[inline]
    pub const fn as_bytes(&self) -> &[u8; 32] {
        &self.0
    }

    #[inline]
    pub const fn to_bytes(self) -> [u8; 32] {
        self.0
    }

    #[inline]
    pub fn as_slice(&self) -> &[u8] {
        &self.0
    }

    #[inline]
    pub fn is_zero(&self) -> bool {
        self.0 == [0u8; 32]
    }

    /// Build from a slice, erroring if the length is wrong.
    ///
    /// SECURITY: never use `copy_from_slice` on untrusted input without a
    /// length check first — it panics, and a panic reachable from network input
    /// is a remote denial of service.
    pub fn from_slice(s: &[u8]) -> Result<Self> {
        if s.len() != Self::LEN {
            return Err(Error::len(Self::LEN, s.len()));
        }
        let mut out = [0u8; 32];
        out.copy_from_slice(s);
        Ok(Hash256(out))
    }

    /// Lowercase hex, 64 characters, no `0x` prefix.
    pub fn to_hex(&self) -> String {
        hex::encode(self.0)
    }

    /// Parse from hex. Accepts an optional `0x` prefix; rejects odd length,
    /// non-hex characters, and wrong length.
    pub fn from_hex(s: &str) -> Result<Self> {
        let s = s.strip_prefix("0x").unwrap_or(s);
        let bytes = hex::decode(s).map_err(hex_err)?;
        Self::from_slice(&bytes)
    }

    /// Short form for logs: first 4 and last 4 bytes, e.g. `0a1b2c3d..8e9fa0b1`.
    ///
    /// Logging full 64-char hashes makes logs unreadable; logging only a prefix
    /// makes collisions in logs plausible. Head+tail is the pragmatic middle.
    pub fn short(&self) -> String {
        format!(
            "{}..{}",
            hex::encode(&self.0[..4]),
            hex::encode(&self.0[28..])
        )
    }

    /// Count of leading zero *bits*. This is the classic (if imprecise) way to
    /// eyeball proof-of-work difficulty — see [`crate::target`] for the real
    /// comparison, which is against a 256-bit threshold, not a bit count.
    pub fn leading_zero_bits(&self) -> u32 {
        let mut n = 0;
        for b in self.0.iter() {
            if *b == 0 {
                n += 8;
            } else {
                n += b.leading_zeros();
                break;
            }
        }
        n
    }
}

impl fmt::Display for Hash256 {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str(&self.to_hex())
    }
}

impl fmt::Debug for Hash256 {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "Hash256({})", self.to_hex())
    }
}

impl fmt::LowerHex for Hash256 {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        if f.alternate() {
            f.write_str("0x")?;
        }
        f.write_str(&self.to_hex())
    }
}

impl FromStr for Hash256 {
    type Err = Error;
    fn from_str(s: &str) -> Result<Self> {
        Self::from_hex(s)
    }
}

impl From<[u8; 32]> for Hash256 {
    fn from(b: [u8; 32]) -> Self {
        Hash256(b)
    }
}

impl AsRef<[u8]> for Hash256 {
    fn as_ref(&self) -> &[u8] {
        &self.0
    }
}

// Hashes are serialised as hex strings in JSON (human readable, copy-pasteable
// into a block explorer). The *consensus* encoding is raw bytes and lives in
// `zavion-codec` — never confuse the two.
impl Serialize for Hash256 {
    fn serialize<S: Serializer>(&self, s: S) -> core::result::Result<S::Ok, S::Error> {
        s.serialize_str(&self.to_hex())
    }
}

impl<'de> Deserialize<'de> for Hash256 {
    fn deserialize<D: Deserializer<'de>>(d: D) -> core::result::Result<Self, D::Error> {
        let s = String::deserialize(d)?;
        Hash256::from_hex(&s).map_err(serde::de::Error::custom)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn hex_roundtrip() {
        let h = Hash256::new([0xabu8; 32]);
        assert_eq!(h.to_hex().len(), 64);
        assert_eq!(Hash256::from_hex(&h.to_hex()).unwrap(), h);
        // 0x prefix accepted
        assert_eq!(Hash256::from_hex(&format!("0x{}", h.to_hex())).unwrap(), h);
    }

    #[test]
    fn rejects_bad_hex() {
        assert!(Hash256::from_hex("zz").is_err());
        assert!(Hash256::from_hex("ab").is_err()); // right charset, wrong length
        assert!(Hash256::from_hex(&"a".repeat(63)).is_err()); // odd length
    }

    #[test]
    fn from_slice_length_checked() {
        assert!(Hash256::from_slice(&[0u8; 31]).is_err());
        assert!(Hash256::from_slice(&[0u8; 33]).is_err());
        assert!(Hash256::from_slice(&[0u8; 32]).is_ok());
    }

    #[test]
    fn ordering_is_big_endian_numeric() {
        // Because the array is in natural byte order, lexicographic ordering of
        // the bytes IS numeric ordering of the 256-bit integer. This is what
        // makes `hash <= target` comparisons work correctly in mining.
        let small = Hash256::new([0u8; 32]);
        let mut big = [0u8; 32];
        big[0] = 1;
        assert!(small < Hash256::new(big));
    }

    #[test]
    fn leading_zero_bits_counts_correctly() {
        assert_eq!(Hash256::ZERO.leading_zero_bits(), 256);
        let mut b = [0u8; 32];
        b[0] = 0b0000_1000;
        assert_eq!(Hash256::new(b).leading_zero_bits(), 4);
        b[0] = 0xff;
        assert_eq!(Hash256::new(b).leading_zero_bits(), 0);
    }

    #[test]
    fn short_form_is_stable() {
        let h =
            Hash256::from_hex("00112233445566778899aabbccddeeff00112233445566778899aabbccddeeff")
                .unwrap();
        assert_eq!(h.short(), "00112233..ccddeeff");
    }
}
