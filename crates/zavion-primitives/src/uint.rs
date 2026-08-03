//! `U256` — a 256-bit unsigned integer.
//!
//! # Why do we need this at all?
//!
//! Proof-of-work asks one question: *is this block hash, interpreted as a
//! 256-bit number, less than or equal to the target?* You cannot answer that
//! with `u64`. You need honest 256-bit arithmetic for three things:
//!
//!   1. `hash <= target`                       (validity of a mined block)
//!   2. `target * actual / expected`           (difficulty retargeting)
//!   3. `work = 2^256 / (target + 1)`          (fork choice: most work wins)
//!
//! # Why not pull in a bignum crate?
//!
//! Because this is 200 lines of well-understood schoolbook arithmetic, and
//! consensus-critical code should have as few third-party dependencies as
//! humanly possible. Every dependency in a consensus path is a supply-chain
//! attack surface *and* a source of "we upgraded and the chain forked". Bitcoin
//! Core ships its own `arith_uint256` for exactly this reason.
//!
//! # Representation
//!
//! Four `u64` limbs, **least-significant first** (`limbs[0]` is the low word).
//! Little-endian limbs make carry propagation a simple forward loop. The
//! *external* byte representation is big-endian, because that is what hashes
//! look like on the wire.
//!
//! ```text
//!   value = limbs[0] + limbs[1]*2^64 + limbs[2]*2^128 + limbs[3]*2^192
//!
//!   to_be_bytes():
//!     ┌──────────┬──────────┬──────────┬──────────┐
//!     │ limbs[3] │ limbs[2] │ limbs[1] │ limbs[0] │
//!     └──────────┴──────────┴──────────┴──────────┘
//!      byte 0..8   8..16      16..24     24..32
//!      most significant  ───────────►  least significant
//! ```

// Clippy's `needless_range_loop` fires on the limb loops below. It is wrong here:
// these loops index up to THREE arrays at once (`self`, `other`, `result`) at
// *different* offsets, and they transcribe schoolbook carry/borrow/shift
// algorithms line for line. An iterator rewrite would be longer and much harder
// to check against the algorithm it implements — and this is arithmetic that
// decides whether a block is valid.
#![allow(clippy::needless_range_loop)]

use core::cmp::Ordering;
use core::fmt;
use core::ops::Not;

use crate::error::{hex_err, Error, Result};
use crate::hash::Hash256;

/// A 256-bit unsigned integer.
#[derive(Clone, Copy, PartialEq, Eq, Hash, Default)]
pub struct U256([u64; 4]);

impl U256 {
    pub const ZERO: U256 = U256([0, 0, 0, 0]);
    pub const ONE: U256 = U256([1, 0, 0, 0]);
    pub const MAX: U256 = U256([u64::MAX; 4]);

    /// Number of bits in the representation.
    pub const BITS: u32 = 256;

    #[inline]
    pub const fn from_u64(v: u64) -> Self {
        U256([v, 0, 0, 0])
    }

    #[inline]
    pub const fn from_limbs(limbs: [u64; 4]) -> Self {
        U256(limbs)
    }

    #[inline]
    pub const fn limbs(&self) -> &[u64; 4] {
        &self.0
    }

    /// Truncating conversion to `u64` (keeps the low 64 bits).
    #[inline]
    pub const fn low_u64(&self) -> u64 {
        self.0[0]
    }

    #[inline]
    pub const fn is_zero(&self) -> bool {
        self.0[0] == 0 && self.0[1] == 0 && self.0[2] == 0 && self.0[3] == 0
    }

    /// Interpret 32 big-endian bytes as a 256-bit integer.
    pub fn from_be_bytes(b: [u8; 32]) -> Self {
        let mut limbs = [0u64; 4];
        for i in 0..4 {
            let mut w = [0u8; 8];
            w.copy_from_slice(&b[i * 8..(i + 1) * 8]);
            // b[0..8] is the MOST significant chunk, so it lands in limbs[3].
            limbs[3 - i] = u64::from_be_bytes(w);
        }
        U256(limbs)
    }

    /// Emit 32 big-endian bytes.
    pub fn to_be_bytes(&self) -> [u8; 32] {
        let mut out = [0u8; 32];
        for i in 0..4 {
            out[i * 8..(i + 1) * 8].copy_from_slice(&self.0[3 - i].to_be_bytes());
        }
        out
    }

    /// A block hash *is* a 256-bit number. This is the conversion that makes
    /// `hash_as_u256 <= target` meaningful.
    pub fn from_hash(h: &Hash256) -> Self {
        Self::from_be_bytes(*h.as_bytes())
    }

    pub fn to_hash(&self) -> Hash256 {
        Hash256::new(self.to_be_bytes())
    }

    /// Position of the highest set bit, plus one. Zero has 0 bits.
    /// (i.e. `bits()` is `floor(log2(v)) + 1`)
    pub fn bits(&self) -> u32 {
        for i in (0..4).rev() {
            if self.0[i] != 0 {
                return (i as u32) * 64 + (64 - self.0[i].leading_zeros());
            }
        }
        0
    }

    /// Test a single bit (0 = least significant).
    #[inline]
    pub fn bit(&self, i: u32) -> bool {
        if i >= 256 {
            return false;
        }
        (self.0[(i / 64) as usize] >> (i % 64)) & 1 == 1
    }

    /// Return a copy with bit `i` set.
    #[inline]
    pub fn with_bit_set(mut self, i: u32) -> Self {
        if i < 256 {
            self.0[(i / 64) as usize] |= 1u64 << (i % 64);
        }
        self
    }

    // ---------------------------------------------------------------------
    // Addition / subtraction
    // ---------------------------------------------------------------------

    pub fn overflowing_add(self, o: Self) -> (Self, bool) {
        let mut r = [0u64; 4];
        let mut carry = 0u64;
        for i in 0..4 {
            let (s1, c1) = self.0[i].overflowing_add(o.0[i]);
            let (s2, c2) = s1.overflowing_add(carry);
            r[i] = s2;
            // c1 and c2 can never both be true: if c1 is set then s1 is small.
            carry = (c1 || c2) as u64;
        }
        (U256(r), carry != 0)
    }

    pub fn checked_add(self, o: Self) -> Option<Self> {
        let (v, ov) = self.overflowing_add(o);
        if ov {
            None
        } else {
            Some(v)
        }
    }

    pub fn wrapping_add(self, o: Self) -> Self {
        self.overflowing_add(o).0
    }

    /// Saturating add — used when accumulating chain work, where saturating at
    /// `U256::MAX` is preferable to panicking a node. (Reaching `U256::MAX`
    /// total work is physically impossible, so this is belt-and-braces.)
    pub fn saturating_add(self, o: Self) -> Self {
        let (v, ov) = self.overflowing_add(o);
        if ov {
            U256::MAX
        } else {
            v
        }
    }

    pub fn overflowing_sub(self, o: Self) -> (Self, bool) {
        let mut r = [0u64; 4];
        let mut borrow = 0u64;
        for i in 0..4 {
            let (d1, b1) = self.0[i].overflowing_sub(o.0[i]);
            let (d2, b2) = d1.overflowing_sub(borrow);
            r[i] = d2;
            borrow = (b1 || b2) as u64;
        }
        (U256(r), borrow != 0)
    }

    pub fn checked_sub(self, o: Self) -> Option<Self> {
        let (v, ov) = self.overflowing_sub(o);
        if ov {
            None
        } else {
            Some(v)
        }
    }

    pub fn wrapping_sub(self, o: Self) -> Self {
        self.overflowing_sub(o).0
    }

    // ---------------------------------------------------------------------
    // Multiplication — schoolbook long multiplication with u128 intermediates
    // ---------------------------------------------------------------------

    pub fn overflowing_mul(self, o: Self) -> (Self, bool) {
        let mut r = [0u64; 4];
        let mut overflow = false;
        for i in 0..4 {
            let mut carry: u128 = 0;
            for j in 0..4 {
                let idx = i + j;
                if idx < 4 {
                    let prod = (self.0[i] as u128) * (o.0[j] as u128) + (r[idx] as u128) + carry;
                    r[idx] = prod as u64;
                    carry = prod >> 64;
                } else if self.0[i] != 0 && o.0[j] != 0 {
                    // A non-zero partial product lands beyond limb 3.
                    overflow = true;
                }
            }
            // Carry falling off the top of limb 3 is also overflow.
            if carry != 0 {
                overflow = true;
            }
        }
        (U256(r), overflow)
    }

    pub fn checked_mul(self, o: Self) -> Option<Self> {
        let (v, ov) = self.overflowing_mul(o);
        if ov {
            None
        } else {
            Some(v)
        }
    }

    pub fn checked_mul_u64(self, o: u64) -> Option<Self> {
        self.checked_mul(U256::from_u64(o))
    }

    // ---------------------------------------------------------------------
    // Division — restoring shift-subtract long division
    // ---------------------------------------------------------------------

    /// Returns `(quotient, remainder)`, or `None` if `divisor` is zero.
    ///
    /// This is the textbook binary long-division algorithm: walk the dividend
    /// from its most significant set bit down to bit 0, shifting bits into a
    /// running remainder and subtracting the divisor whenever it fits.
    ///
    /// Cost is O(bits) = at most 256 iterations. That is slow compared to a
    /// Knuth algorithm-D implementation, but division appears only in
    /// difficulty retargeting and work computation — a handful of times per
    /// block, not per hash. **Optimise the mining inner loop, not this.**
    pub fn div_mod(self, divisor: Self) -> Option<(Self, Self)> {
        if divisor.is_zero() {
            return None;
        }
        if self < divisor {
            return Some((U256::ZERO, self));
        }
        let mut quotient = U256::ZERO;
        let mut rem = U256::ZERO;
        // Start from the highest set bit of the dividend.
        for i in (0..self.bits()).rev() {
            rem = rem.shl(1);
            if self.bit(i) {
                rem = rem.with_bit_set(0);
            }
            if rem >= divisor {
                rem = rem.wrapping_sub(divisor);
                quotient = quotient.with_bit_set(i);
            }
        }
        Some((quotient, rem))
    }

    pub fn checked_div(self, divisor: Self) -> Option<Self> {
        self.div_mod(divisor).map(|(q, _)| q)
    }

    pub fn checked_rem(self, divisor: Self) -> Option<Self> {
        self.div_mod(divisor).map(|(_, r)| r)
    }

    // ---------------------------------------------------------------------
    // Shifts
    // ---------------------------------------------------------------------

    /// Left shift.
    ///
    /// Deliberately NOT `impl std::ops::Shl`: our semantics differ from the
    /// standard operator. A shift of 256 or more yields zero here, whereas
    /// `u64 << 64` panics in debug and is UB-adjacent in release. Difficulty
    /// maths shifts by computed amounts that can legitimately exceed the width,
    /// and saturating to zero is the mathematically correct answer. Wearing the
    /// `Shl` trait while behaving differently from every other `Shl` would be a
    /// trap for the next reader.
    #[allow(clippy::should_implement_trait)]
    pub fn shl(self, n: u32) -> Self {
        if n >= 256 {
            return U256::ZERO;
        }
        let word = (n / 64) as usize;
        let bit = n % 64;
        let mut r = [0u64; 4];
        for i in (word..4).rev() {
            let mut v = self.0[i - word] << bit;
            // `>> (64 - bit)` is UB when bit == 0, hence the guard.
            if bit > 0 && i > word {
                v |= self.0[i - word - 1] >> (64 - bit);
            }
            r[i] = v;
        }
        U256(r)
    }

    /// Right shift. See [`U256::shl`] for why this is not `std::ops::Shr`.
    #[allow(clippy::should_implement_trait)]
    pub fn shr(self, n: u32) -> Self {
        if n >= 256 {
            return U256::ZERO;
        }
        let word = (n / 64) as usize;
        let bit = n % 64;
        let mut r = [0u64; 4];
        for i in 0..(4 - word) {
            let mut v = self.0[i + word] >> bit;
            if bit > 0 && i + word + 1 < 4 {
                v |= self.0[i + word + 1] << (64 - bit);
            }
            r[i] = v;
        }
        U256(r)
    }

    // ---------------------------------------------------------------------
    // Hex
    // ---------------------------------------------------------------------

    pub fn to_hex(&self) -> String {
        hex::encode(self.to_be_bytes())
    }

    pub fn from_hex(s: &str) -> Result<Self> {
        let s = s.strip_prefix("0x").unwrap_or(s);
        // Left-pad to 64 hex chars so short literals like "1f" work.
        if s.len() > 64 {
            return Err(Error::InvalidHex(format!("too long: {} chars", s.len())));
        }
        let padded = format!("{:0>64}", s);
        let bytes = hex::decode(&padded).map_err(hex_err)?;
        let mut arr = [0u8; 32];
        arr.copy_from_slice(&bytes);
        Ok(U256::from_be_bytes(arr))
    }
}

// Manual Ord: compare limbs from most significant down. Deriving would compare
// limbs[0] first, which is the *least* significant — silently wrong.
impl Ord for U256 {
    fn cmp(&self, other: &Self) -> Ordering {
        for i in (0..4).rev() {
            match self.0[i].cmp(&other.0[i]) {
                Ordering::Equal => continue,
                non_eq => return non_eq,
            }
        }
        Ordering::Equal
    }
}

impl PartialOrd for U256 {
    fn partial_cmp(&self, other: &Self) -> Option<Ordering> {
        Some(self.cmp(other))
    }
}

/// Bitwise NOT — needed for the `2^256 / (target+1)` identity in
/// [`crate::target::work_from_target`].
///
/// Unlike the shifts, this matches `std::ops::Not` exactly, so it gets the real
/// trait and you can write `!target`.
impl Not for U256 {
    type Output = U256;
    fn not(self) -> U256 {
        U256([!self.0[0], !self.0[1], !self.0[2], !self.0[3]])
    }
}

impl From<u64> for U256 {
    fn from(v: u64) -> Self {
        U256::from_u64(v)
    }
}

impl From<u32> for U256 {
    fn from(v: u32) -> Self {
        U256::from_u64(v as u64)
    }
}

/// Decimal display, produced by repeated division by 10.
/// At most 78 iterations (10^78 > 2^256), so this is cheap enough for logs.
impl fmt::Display for U256 {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        if self.is_zero() {
            return f.write_str("0");
        }
        let ten = U256::from_u64(10);
        let mut digits = Vec::with_capacity(78);
        let mut cur = *self;
        while !cur.is_zero() {
            let (q, r) = cur.div_mod(ten).expect("10 != 0");
            digits.push(b'0' + r.low_u64() as u8);
            cur = q;
        }
        digits.reverse();
        f.write_str(core::str::from_utf8(&digits).expect("ascii digits"))
    }
}

impl fmt::Debug for U256 {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "U256(0x{})", self.to_hex())
    }
}

impl fmt::LowerHex for U256 {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        if f.alternate() {
            f.write_str("0x")?;
        }
        f.write_str(&self.to_hex())
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn u(v: u64) -> U256 {
        U256::from_u64(v)
    }

    #[test]
    fn be_bytes_roundtrip() {
        let mut b = [0u8; 32];
        for (i, x) in b.iter_mut().enumerate() {
            *x = i as u8;
        }
        let v = U256::from_be_bytes(b);
        assert_eq!(v.to_be_bytes(), b);
        // byte 31 is the least significant
        assert_eq!(v.low_u64() & 0xff, 31);
    }

    #[test]
    fn one_is_one_byte_at_the_end() {
        let b = U256::ONE.to_be_bytes();
        assert_eq!(b[31], 1);
        assert!(b[..31].iter().all(|x| *x == 0));
    }

    #[test]
    fn ordering_is_numeric_not_limbwise() {
        // limbs[0] of `a` is larger, but `b` has a higher limb set.
        let a = U256::from_limbs([u64::MAX, 0, 0, 0]);
        let b = U256::from_limbs([0, 1, 0, 0]);
        assert!(a < b, "must compare from the most significant limb down");
    }

    #[test]
    fn add_carries_across_limbs() {
        let a = U256::from_limbs([u64::MAX, 0, 0, 0]);
        let (sum, ov) = a.overflowing_add(U256::ONE);
        assert!(!ov);
        assert_eq!(sum, U256::from_limbs([0, 1, 0, 0]));
    }

    #[test]
    fn add_detects_overflow() {
        assert!(U256::MAX.checked_add(U256::ONE).is_none());
        assert_eq!(U256::MAX.saturating_add(U256::ONE), U256::MAX);
    }

    #[test]
    fn sub_borrows_across_limbs() {
        let a = U256::from_limbs([0, 1, 0, 0]);
        assert_eq!(
            a.checked_sub(U256::ONE).unwrap(),
            U256::from_limbs([u64::MAX, 0, 0, 0])
        );
        assert!(U256::ZERO.checked_sub(U256::ONE).is_none());
    }

    #[test]
    fn mul_basic_and_overflow() {
        assert_eq!(u(6).checked_mul(u(7)).unwrap(), u(42));
        // 2^128 * 2^128 == 2^256 -> overflow
        let two_128 = U256::ONE.shl(128);
        assert!(two_128.checked_mul(two_128).is_none());
        // 2^127 * 2^128 == 2^255 -> fits
        let two_127 = U256::ONE.shl(127);
        assert_eq!(two_127.checked_mul(two_128).unwrap(), U256::ONE.shl(255));
    }

    #[test]
    fn mul_carries_correctly() {
        let a = U256::from_u64(u64::MAX);
        let r = a.checked_mul(a).unwrap();
        // (2^64-1)^2 = 2^128 - 2^65 + 1
        let expected = U256::ONE
            .shl(128)
            .wrapping_sub(U256::ONE.shl(65))
            .wrapping_add(U256::ONE);
        assert_eq!(r, expected);
    }

    #[test]
    fn div_mod_basic() {
        let (q, r) = u(100).div_mod(u(7)).unwrap();
        assert_eq!(q, u(14));
        assert_eq!(r, u(2));
        assert!(u(1).div_mod(U256::ZERO).is_none());
        // divisor larger than dividend
        let (q, r) = u(3).div_mod(u(10)).unwrap();
        assert_eq!(q, U256::ZERO);
        assert_eq!(r, u(3));
    }

    #[test]
    fn div_mod_large() {
        let big = U256::ONE.shl(200);
        let (q, r) = big.div_mod(U256::ONE.shl(100)).unwrap();
        assert_eq!(q, U256::ONE.shl(100));
        assert_eq!(r, U256::ZERO);
    }

    #[test]
    fn div_mod_matches_multiplication() {
        // Property: a == q*b + r,  and r < b
        let a = U256::from_limbs([0xdead_beef_cafe_babe, 0x0123_4567_89ab_cdef, 7, 0]);
        let b = U256::from_limbs([0xffff_0000_ffff_0000, 3, 0, 0]);
        let (q, r) = a.div_mod(b).unwrap();
        assert!(r < b);
        let back = q.checked_mul(b).unwrap().checked_add(r).unwrap();
        assert_eq!(back, a);
    }

    #[test]
    fn shifts() {
        assert_eq!(U256::ONE.shl(64), U256::from_limbs([0, 1, 0, 0]));
        assert_eq!(U256::ONE.shl(255).shr(255), U256::ONE);
        assert_eq!(U256::ONE.shl(256), U256::ZERO);
        assert_eq!(U256::MAX.shr(256), U256::ZERO);
        // shift by 0 must be identity (guards the `64 - bit` UB path)
        assert_eq!(U256::MAX.shl(0), U256::MAX);
        assert_eq!(U256::MAX.shr(0), U256::MAX);
        // cross-limb shift with a non-zero bit offset
        assert_eq!(U256::from_limbs([0, 0, 0, 1]).shr(191), U256::from_u64(2));
    }

    #[test]
    fn bits_counts_msb() {
        assert_eq!(U256::ZERO.bits(), 0);
        assert_eq!(U256::ONE.bits(), 1);
        assert_eq!(u(255).bits(), 8);
        assert_eq!(u(256).bits(), 9);
        assert_eq!(U256::MAX.bits(), 256);
        assert_eq!(U256::ONE.shl(200).bits(), 201);
    }

    #[test]
    fn not_is_complement() {
        assert_eq!(!U256::ZERO, U256::MAX);
        assert_eq!(!U256::MAX, U256::ZERO);
        assert_eq!(!!U256::from_u64(12345), U256::from_u64(12345));
    }

    #[test]
    fn decimal_display() {
        assert_eq!(U256::ZERO.to_string(), "0");
        assert_eq!(u(1234567890).to_string(), "1234567890");
        // 2^64 exactly
        assert_eq!(U256::ONE.shl(64).to_string(), "18446744073709551616");
        // 2^256 - 1
        assert_eq!(
            U256::MAX.to_string(),
            "115792089237316195423570985008687907853269984665640564039457584007913129639935"
        );
    }

    #[test]
    fn hex_parsing_pads_left() {
        assert_eq!(U256::from_hex("1f").unwrap(), u(31));
        assert_eq!(U256::from_hex("0x1f").unwrap(), u(31));
        assert!(U256::from_hex(&"a".repeat(65)).is_err());
    }
}
