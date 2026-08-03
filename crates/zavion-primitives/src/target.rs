//! Difficulty targets — the 32-bit "compact" encoding, and chain work.
//!
//! # The core idea of proof-of-work
//!
//! A block is valid if `U256::from(block_hash) <= target`. SHA-256 output is
//! (as far as anyone knows) uniformly distributed, so the probability that one
//! random hash attempt succeeds is:
//!
//! ```text
//!     P(success) = (target + 1) / 2^256
//!
//!     expected attempts = 2^256 / (target + 1)      <- this is "work"
//! ```
//!
//! **A lower target is harder.** Halve the target and you double the expected
//! number of hashes. There is no way to do better than brute force, and no way
//! to prove you did the work other than showing the hash — that asymmetry is the
//! whole trick.
//!
//! # Why a 32-bit "compact" encoding instead of just storing 32 bytes?
//!
//! The target lives in every block header, and every byte of the header is
//! hashed on every single mining attempt — trillions of times per second across
//! the network. Bitcoin squeezed the target into 4 bytes as a floating-point-ish
//! value: a 1-byte exponent and a 3-byte mantissa.
//!
//! ```text
//!   0x1d00ffff
//!     ├┘└──┬─┘
//!     │    └── mantissa = 0x00ffff   (23 bits + 1 sign bit)
//!     └─────── exponent = 0x1d = 29
//!
//!   target = mantissa * 256^(exponent - 3)
//!          = 0x00ffff * 256^26
//!          = 0x00000000FFFF0000000000000000000000000000000000000000000000000000
//! ```
//!
//! The cost of that compression is that **most 256-bit numbers are not
//! representable**, so `to_target(from_target(x))` is lossy for arbitrary `x`.
//! It is *not* lossy for values that came from a compact encoding — that
//! round-trip is what consensus depends on, and it is tested below.
//!
//! # The famous footgun: the sign bit
//!
//! Bitcoin inherited this format from OpenSSL's `BN_bn2mpi`, which encodes
//! *signed* numbers. Bit 0x00800000 of the mantissa is a sign bit. A negative
//! target is meaningless, but the bit still exists, and if the top byte of a
//! mantissa would be >= 0x80 the encoder must shift right and bump the exponent.
//! Forgetting this produces a target that decodes to a *negative* number.
//! We reject the sign bit outright and handle the shift on encode.

use core::fmt;

use serde::{Deserialize, Serialize};

use crate::error::{Error, Result};
use crate::hash::Hash256;
use crate::uint::U256;

/// The 32-bit packed difficulty target found in a block header (`nBits`).
#[derive(Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash, Serialize, Deserialize)]
#[serde(transparent)]
pub struct CompactTarget(u32);

/// Easiest target allowed on mainnet — "difficulty 1".
///
/// `0x1d00ffff` = `0xffff * 256^26` ≈ `2^224`, i.e. about `2^32` hash attempts
/// per block. This is Bitcoin's value and it is a reasonable floor: it prevents
/// difficulty from ever falling so low that a laptop could rewrite history.
pub const MAX_TARGET_MAINNET: CompactTarget = CompactTarget(0x1d00_ffff);

/// Easiest target on the public testnet — ~2^24 attempts, ~256x easier than
/// mainnet, so a single machine can still produce blocks.
pub const MAX_TARGET_TESTNET: CompactTarget = CompactTarget(0x1e0f_ffff);

/// Development / regression networks: essentially "any hash wins".
/// `0x207fffff` ≈ `2^255`, so roughly every second attempt succeeds. Integration
/// tests must not spend real CPU on proof-of-work.
pub const MAX_TARGET_DEVNET: CompactTarget = CompactTarget(0x207f_ffff);

impl CompactTarget {
    #[inline]
    pub const fn from_u32(v: u32) -> Self {
        CompactTarget(v)
    }

    #[inline]
    pub const fn to_u32(self) -> u32 {
        self.0
    }

    #[inline]
    pub const fn exponent(self) -> u32 {
        self.0 >> 24
    }

    #[inline]
    pub const fn mantissa(self) -> u32 {
        self.0 & 0x007f_ffff
    }

    /// Expand the compact form into a full 256-bit target.
    ///
    /// Errors on the sign bit and on values that would not fit in 256 bits.
    /// Both are consensus-relevant: every node must reject the same headers.
    pub fn to_target(self) -> Result<U256> {
        let bits = self.0;

        if bits & 0x0080_0000 != 0 {
            return Err(Error::InvalidCompactTarget(bits, "sign bit is set"));
        }

        let exponent = self.exponent();
        let mantissa = self.mantissa();

        // A zero mantissa means a zero target: no hash can ever be <= 0 except
        // the all-zero hash, which is a preimage attack. Representable, but
        // never valid in a header — the consensus layer rejects it separately.
        if mantissa == 0 {
            return Ok(U256::ZERO);
        }

        let target = if exponent <= 3 {
            // Small exponent: the mantissa is shifted *down*.
            U256::from_u64((mantissa >> (8 * (3 - exponent))) as u64)
        } else {
            let shift = 8 * (exponent - 3);
            let m = U256::from_u64(mantissa as u64);
            if shift >= 256 || m.bits() + shift > 256 {
                return Err(Error::InvalidCompactTarget(bits, "overflows 256 bits"));
            }
            m.shl(shift)
        };

        Ok(target)
    }

    /// Pack a 256-bit target into the compact form (lossy for arbitrary input).
    pub fn from_target(target: U256) -> Self {
        // Number of bytes needed to hold the value.
        let mut size = target.bits().div_ceil(8);

        let mut compact: u64 = if size <= 3 {
            target.low_u64() << (8 * (3 - size))
        } else {
            target.shr(8 * (size - 3)).low_u64()
        };

        // If the top bit of the 3-byte mantissa is set it would be read back as
        // the sign bit. Shift the mantissa down a byte and bump the exponent.
        if compact & 0x0080_0000 != 0 {
            compact >>= 8;
            size += 1;
        }

        CompactTarget((compact as u32) | (size << 24))
    }

    /// Expected number of hash attempts to find a block at this target:
    /// `2^256 / (target + 1)`.
    ///
    /// This is the quantity that fork choice sums. **Never sum difficulty or
    /// block counts instead** — see [`work_from_target`].
    pub fn work(self) -> Result<U256> {
        Ok(work_from_target(self.to_target()?))
    }

    /// Bitcoin-style human "difficulty": how many times harder than the easiest
    /// allowed target. Purely cosmetic — never use it in consensus maths.
    pub fn difficulty(self, max_target: CompactTarget) -> f64 {
        let (Ok(t), Ok(max)) = (self.to_target(), max_target.to_target()) else {
            return 0.0;
        };
        if t.is_zero() {
            return f64::INFINITY;
        }
        // Scale both down to fit an f64 without losing the ratio.
        let shift = t.bits().max(max.bits()).saturating_sub(53);
        let a = max.shr(shift).low_u64() as f64;
        let b = t.shr(shift).low_u64() as f64;
        if b == 0.0 {
            f64::INFINITY
        } else {
            a / b
        }
    }

    /// Does this hash satisfy this target?
    pub fn is_met_by(self, hash: &Hash256) -> Result<bool> {
        Ok(U256::from_hash(hash) <= self.to_target()?)
    }
}

/// `work = 2^256 / (target + 1)`
///
/// # The trick
///
/// `2^256` does not fit in a `U256`. Bitcoin's `GetBlockProof` works around it
/// with an identity: since `2^256 - (target+1) = ~target` when `target < 2^256`,
///
/// ```text
///     2^256 / (target+1) = (2^256 - target - 1) / (target+1) + 1
///                        = (~target)            / (target+1) + 1
/// ```
///
/// which is entirely computable in 256 bits. This is a genuinely lovely piece of
/// arithmetic and is worth internalising: when a quantity overflows your word
/// size, look for an algebraic identity before you reach for a bigger integer.
pub fn work_from_target(target: U256) -> U256 {
    match target.checked_add(U256::ONE) {
        // target == U256::MAX: 2^256 / 2^256 == 1.
        None => U256::ONE,
        Some(denom) => (!target)
            .checked_div(denom)
            .unwrap_or(U256::ZERO)
            .saturating_add(U256::ONE),
    }
}

impl fmt::Display for CompactTarget {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "{:#010x}", self.0)
    }
}

impl fmt::Debug for CompactTarget {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self.to_target() {
            Ok(t) => write!(f, "CompactTarget({:#010x} -> 0x{})", self.0, t.to_hex()),
            Err(_) => write!(f, "CompactTarget({:#010x} -> INVALID)", self.0),
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn bitcoin_genesis_bits_expand_correctly() {
        // The single most-checked constant in the entire industry.
        let t = MAX_TARGET_MAINNET.to_target().unwrap();
        assert_eq!(
            t.to_hex(),
            "00000000ffff0000000000000000000000000000000000000000000000000000"
        );
    }

    #[test]
    fn devnet_target_is_nearly_everything() {
        let t = MAX_TARGET_DEVNET.to_target().unwrap();
        // 0x7fffff << 232 -> 255 bits set high, i.e. about half of all hashes win.
        assert_eq!(t.bits(), 255);
    }

    #[test]
    fn compact_roundtrip_is_exact_for_normalised_values() {
        // "Normalised" means the mantissa's top byte is non-zero and the sign
        // bit is clear. Only such encodings survive a round trip — a value like
        // 0x03001234 carries leading mantissa zeros that the encoder strips,
        // and re-encoding yields the equivalent 0x02123400 instead.
        for bits in [
            0x1d00_ffffu32, // mainnet difficulty 1 (Bitcoin genesis nBits)
            0x1e0f_ffff,    // testnet
            0x207f_ffff,    // devnet
            0x0312_3456,    // exponent exactly 3 (no shift)
            0x0412_3456,    // exponent 4 (one byte up)
            0x1b04_864c,    // real Bitcoin mainnet nBits, ~2013
            0x1a05_db8b,    // real Bitcoin mainnet nBits, ~2014
        ] {
            let c = CompactTarget::from_u32(bits);
            let t = c.to_target().unwrap();
            assert_eq!(
                CompactTarget::from_target(t),
                c,
                "roundtrip failed for {bits:#010x}"
            );
        }
    }

    #[test]
    fn denormalised_encodings_normalise_rather_than_roundtrip() {
        // Documents the lossy direction explicitly so nobody "fixes" it later.
        let denorm = CompactTarget::from_u32(0x0300_1234);
        let t = denorm.to_target().unwrap();
        assert_eq!(t, U256::from_u64(0x1234));
        let renorm = CompactTarget::from_target(t);
        assert_eq!(renorm, CompactTarget::from_u32(0x0212_3400));
        // ...but both expand to the same target, so consensus is unaffected as
        // long as headers are compared by their *stored* bits, never re-encoded.
        assert_eq!(renorm.to_target().unwrap(), t);
    }

    #[test]
    fn small_exponents_shift_down() {
        // exponent 1: mantissa >> 16
        assert_eq!(
            CompactTarget::from_u32(0x0100_ff00).to_target().unwrap(),
            U256::from_u64(0)
        );
        assert_eq!(
            CompactTarget::from_u32(0x0112_3456).to_target().unwrap(),
            U256::from_u64(0x12)
        );
        assert_eq!(
            CompactTarget::from_u32(0x0212_3456).to_target().unwrap(),
            U256::from_u64(0x1234)
        );
        assert_eq!(
            CompactTarget::from_u32(0x0312_3456).to_target().unwrap(),
            U256::from_u64(0x123456)
        );
        assert_eq!(
            CompactTarget::from_u32(0x0412_3456).to_target().unwrap(),
            U256::from_u64(0x1234_5600)
        );
    }

    #[test]
    fn sign_bit_is_rejected() {
        // 0x00800000 set in the mantissa.
        let c = CompactTarget::from_u32(0x0480_0000);
        assert!(matches!(
            c.to_target(),
            Err(Error::InvalidCompactTarget(_, "sign bit is set"))
        ));
    }

    #[test]
    fn encoder_avoids_producing_the_sign_bit() {
        // A target whose top mantissa byte is >= 0x80 must be re-normalised.
        let t = U256::from_u64(0x0080_0000);
        let c = CompactTarget::from_target(t);
        assert_eq!(c.to_u32() & 0x0080_0000, 0, "encoder emitted the sign bit");
        assert_eq!(
            c.to_target().unwrap(),
            t,
            "renormalisation must be lossless"
        );
    }

    #[test]
    fn overflowing_exponent_rejected() {
        // exponent 0x22 = 34 -> shift 248, mantissa 0xffffff needs 24 bits.
        // 24 + 248 = 272 > 256.
        assert!(CompactTarget::from_u32(0x22ff_ffff).to_target().is_err());
    }

    #[test]
    fn zero_mantissa_is_zero_target() {
        assert_eq!(
            CompactTarget::from_u32(0x1d00_0000).to_target().unwrap(),
            U256::ZERO
        );
    }

    #[test]
    fn work_is_inversely_proportional_to_target() {
        let easy = MAX_TARGET_DEVNET.work().unwrap();
        let mid = MAX_TARGET_TESTNET.work().unwrap();
        let hard = MAX_TARGET_MAINNET.work().unwrap();
        assert!(easy < mid, "easier target must be less work");
        assert!(mid < hard);
    }

    #[test]
    fn work_exact_small_values() {
        // target = 0 -> 2^256/1 saturates to MAX (never occurs in practice)
        assert_eq!(work_from_target(U256::ZERO), U256::MAX);
        // target = 1 -> 2^256/2 = 2^255
        assert_eq!(work_from_target(U256::ONE), U256::ONE.shl(255));
        // target = 3 -> 2^256/4 = 2^254
        assert_eq!(work_from_target(U256::from_u64(3)), U256::ONE.shl(254));
        // target = MAX -> 1
        assert_eq!(work_from_target(U256::MAX), U256::ONE);
    }

    #[test]
    fn halving_the_target_doubles_the_work() {
        let t = U256::ONE.shl(200).wrapping_sub(U256::ONE);
        let w1 = work_from_target(t);
        let w2 = work_from_target(t.shr(1));
        // Allow the off-by-one from integer division at the boundary.
        let ratio = w2.div_mod(w1).unwrap().0;
        assert_eq!(ratio, U256::from_u64(2));
    }

    #[test]
    fn difficulty_one_is_one() {
        let d = MAX_TARGET_MAINNET.difficulty(MAX_TARGET_MAINNET);
        assert!((d - 1.0).abs() < 1e-9, "got {d}");
    }

    #[test]
    fn is_met_by_compares_numerically() {
        let c = CompactTarget::from_u32(0x0300_ffff); // target = 0x00ffff
        let mut low = [0u8; 32];
        low[31] = 1; // value 1
        assert!(c.is_met_by(&Hash256::new(low)).unwrap());

        let mut high = [0u8; 32];
        high[0] = 1; // value 2^248, astronomically above target
        assert!(!c.is_met_by(&Hash256::new(high)).unwrap());

        // Exactly equal to the target must be accepted (<=, not <).
        let exact = CompactTarget::from_u32(0x0300_ffff).to_target().unwrap();
        assert!(c.is_met_by(&exact.to_hash()).unwrap());
    }
}
