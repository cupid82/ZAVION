//! `Amount` — a quantity of Zavion (ZON), stored in the smallest indivisible
//! unit, the **zep**.
//!
//! ```text
//!   1 ZON = 100_000_000 zep   (1e8, same granularity as a bitcoin satoshi)
//! ```
//!
//! # Rule #1 of money in software: NEVER use floating point.
//!
//! `0.1 + 0.2 != 0.3` in IEEE-754. A blockchain that used `f64` for balances
//! would produce different results on different rounding modes, different
//! compilers, and different CPUs — which means **nodes would disagree about who
//! owns what**. That is a chain split. Money is *always* a scaled integer.
//!
//! # Why `u64` and not `u128`/`U256`?
//!
//! Ethereum uses 256-bit balances (wei, 1e18 per ether). That was a design
//! error with a long tail of costs: every balance add is a bignum operation,
//! every storage slot is 32 bytes, and gas accounting has to price 256-bit
//! arithmetic. Zavion caps total supply at 100,000,000 ZON:
//!
//! ```text
//!   cap = 100_000_000 ZON * 1e8 zep/ZON = 1e16 zep
//!   u64::MAX                            ≈ 1.844e19
//!   headroom                            ≈ 1844x
//! ```
//!
//! That headroom is the point: you can sum every output in a block — even every
//! coin in existence, a thousand times over — without overflowing. Native u64
//! arithmetic is one CPU instruction. Bitcoin made the same choice.
//!
//! # Rule #2: every arithmetic operation is checked.
//!
//! There is no `impl Add for Amount`. Addition returns `Option`/`Result` and the
//! caller must handle the overflow case. A silent wrap in a balance computation
//! is a mint-infinite-money bug — CVE-2018-17144 (Bitcoin) and the 2010 value
//! overflow incident (184 billion BTC created in block 74638) are both in this
//! family.

use core::fmt;
use core::str::FromStr;

use serde::{Deserialize, Deserializer, Serialize, Serializer};

use crate::error::{Error, Result};

/// Zeps in one ZON.
pub const ZEPS_PER_ZON: u64 = 100_000_000;

/// Number of decimal places displayed (log10 of `ZEPS_PER_ZON`).
pub const DECIMALS: u32 = 8;

/// Hard cap on the Zavion monetary base: 100,000,000 ZON.
///
/// This is a *consensus rule*, not a suggestion. Any state transition that
/// would push total issuance above this value is invalid.
pub const TOTAL_SUPPLY_CAP: Amount = Amount(100_000_000 * ZEPS_PER_ZON);

/// A quantity of ZON, denominated in zeps.
#[derive(Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash, Default)]
pub struct Amount(u64);

impl Amount {
    pub const ZERO: Amount = Amount(0);
    pub const ONE_ZEP: Amount = Amount(1);
    pub const ONE_ZON: Amount = Amount(ZEPS_PER_ZON);

    #[inline]
    pub const fn from_zeps(z: u64) -> Self {
        Amount(z)
    }

    #[inline]
    pub const fn to_zeps(self) -> u64 {
        self.0
    }

    #[inline]
    pub const fn is_zero(self) -> bool {
        self.0 == 0
    }

    /// Construct from a whole number of ZON. Errors on overflow.
    pub fn from_zon(whole: u64) -> Result<Self> {
        whole
            .checked_mul(ZEPS_PER_ZON)
            .map(Amount)
            .ok_or(Error::AmountOverflow)
    }

    /// Is this amount within the consensus supply cap?
    ///
    /// Call this on every value that enters the ledger from untrusted input.
    /// A transaction output of `u64::MAX` zeps must be rejected *before* it is
    /// ever summed with anything.
    pub fn is_within_cap(self) -> bool {
        self.0 <= TOTAL_SUPPLY_CAP.0
    }

    pub fn check_cap(self) -> Result<Self> {
        if self.is_within_cap() {
            Ok(self)
        } else {
            Err(Error::AmountAboveCap)
        }
    }

    // -- checked arithmetic; there are deliberately no `Add`/`Sub` impls ----

    #[inline]
    pub fn checked_add(self, o: Self) -> Option<Self> {
        self.0.checked_add(o.0).map(Amount)
    }

    #[inline]
    pub fn checked_sub(self, o: Self) -> Option<Self> {
        self.0.checked_sub(o.0).map(Amount)
    }

    #[inline]
    pub fn checked_mul(self, k: u64) -> Option<Self> {
        self.0.checked_mul(k).map(Amount)
    }

    /// Integer division, truncating. Used for fee-rate maths.
    #[inline]
    pub fn checked_div(self, k: u64) -> Option<Self> {
        self.0.checked_div(k).map(Amount)
    }

    #[inline]
    pub fn saturating_sub(self, o: Self) -> Self {
        Amount(self.0.saturating_sub(o.0))
    }

    #[inline]
    pub fn saturating_add(self, o: Self) -> Self {
        Amount(self.0.saturating_add(o.0))
    }

    /// Sum an iterator with overflow *and* cap checking. This is the function
    /// you want when totalling transaction outputs.
    pub fn checked_sum<I: IntoIterator<Item = Amount>>(iter: I) -> Result<Amount> {
        let mut acc = Amount::ZERO;
        for a in iter {
            acc = acc.checked_add(a).ok_or(Error::AmountOverflow)?;
            // Fail fast: a running total above the cap can never become valid.
            if !acc.is_within_cap() {
                return Err(Error::AmountAboveCap);
            }
        }
        Ok(acc)
    }

    /// Parse a decimal ZON string such as `"12.5"`, `"0.00000001"`, `"100"`.
    ///
    /// Strict by design — it rejects:
    ///   * signs (`-1`, `+1`)
    ///   * a bare fraction (`.5`) — write `0.5`
    ///   * more than 8 decimal places (that value is not representable)
    ///   * whitespace inside, exponents, thousands separators
    ///   * anything that overflows the cap
    ///
    /// Being liberal in what you accept is a virtue in HTML parsers and a
    /// catastrophe in financial parsers.
    pub fn from_zon_str(s: &str) -> Result<Self> {
        let bad = || Error::InvalidAmount(s.to_string());

        let t = s.trim();
        if t.is_empty() {
            return Err(bad());
        }

        let (int_part, frac_part) = match t.split_once('.') {
            // A decimal point must be followed by at least one digit. `"1."` is
            // a typo, not a number — accepting it would mean two spellings of
            // the same value, and canonical input parsing is how you avoid
            // "the UI showed 1. and the signed transaction said 1".
            Some((_, "")) => return Err(bad()),
            Some((i, f)) => (i, f),
            None => (t, ""),
        };

        if int_part.is_empty() || !int_part.bytes().all(|c| c.is_ascii_digit()) {
            return Err(bad());
        }
        if !frac_part.bytes().all(|c| c.is_ascii_digit()) {
            return Err(bad());
        }
        if frac_part.len() > DECIMALS as usize {
            return Err(Error::InvalidAmount(format!(
                "{s}: more than {DECIMALS} decimal places"
            )));
        }

        let whole: u64 = int_part.parse().map_err(|_| bad())?;

        // Right-pad the fraction to exactly 8 digits: "5" -> "50000000".
        let mut frac_digits = String::with_capacity(DECIMALS as usize);
        frac_digits.push_str(frac_part);
        while frac_digits.len() < DECIMALS as usize {
            frac_digits.push('0');
        }
        let frac: u64 = frac_digits.parse().map_err(|_| bad())?;

        let zeps = whole
            .checked_mul(ZEPS_PER_ZON)
            .and_then(|v| v.checked_add(frac))
            .ok_or(Error::AmountOverflow)?;

        Amount(zeps).check_cap()
    }

    /// Full-precision decimal string, always 8 places: `"1.50000000"`.
    /// Unambiguous, and lines up nicely in columns.
    pub fn to_zon_string(self) -> String {
        format!(
            "{}.{:0width$}",
            self.0 / ZEPS_PER_ZON,
            self.0 % ZEPS_PER_ZON,
            width = DECIMALS as usize
        )
    }

    /// Decimal string with trailing zeros removed: `"1.5"`, `"100"`.
    /// For human-facing UI only — never for anything that gets re-parsed and
    /// compared for equality.
    pub fn to_zon_string_trimmed(self) -> String {
        let s = self.to_zon_string();
        let s = s.trim_end_matches('0');
        s.trim_end_matches('.').to_string()
    }
}

impl fmt::Display for Amount {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "{} ZON", self.to_zon_string())
    }
}

impl fmt::Debug for Amount {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "Amount({} zep = {} ZON)", self.0, self.to_zon_string())
    }
}

impl FromStr for Amount {
    type Err = Error;
    fn from_str(s: &str) -> Result<Self> {
        Amount::from_zon_str(s)
    }
}

// JSON carries the raw zep count as a *string*.
//
// Why a string? Because JSON numbers are IEEE-754 doubles in JavaScript, and
// doubles lose precision above 2^53 ≈ 9.007e15 — which is *below* our 1e16 cap.
// A browser wallet reading a JSON number balance would silently round. Every
// serious chain API returns amounts as strings. Ethereum returns hex strings for
// the same reason.
impl Serialize for Amount {
    fn serialize<S: Serializer>(&self, s: S) -> core::result::Result<S::Ok, S::Error> {
        s.serialize_str(&self.0.to_string())
    }
}

impl<'de> Deserialize<'de> for Amount {
    fn deserialize<D: Deserializer<'de>>(d: D) -> core::result::Result<Self, D::Error> {
        let s = String::deserialize(d)?;
        let z: u64 = s.parse().map_err(serde::de::Error::custom)?;
        Ok(Amount(z))
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn cap_fits_u64_with_room_to_spare() {
        assert_eq!(TOTAL_SUPPLY_CAP.to_zeps(), 10_000_000_000_000_000);
        // We can add the entire money supply to itself 1000+ times without
        // overflowing. This is the invariant that lets us use u64 safely.
        assert!(TOTAL_SUPPLY_CAP.to_zeps().checked_mul(1000).is_some());
    }

    #[test]
    fn display_is_full_precision() {
        assert_eq!(Amount::from_zeps(150_000_000).to_zon_string(), "1.50000000");
        assert_eq!(Amount::from_zeps(1).to_zon_string(), "0.00000001");
        assert_eq!(Amount::ZERO.to_zon_string(), "0.00000000");
        assert_eq!(Amount::from_zeps(150_000_000).to_string(), "1.50000000 ZON");
    }

    #[test]
    fn trimmed_display() {
        assert_eq!(
            Amount::from_zeps(150_000_000).to_zon_string_trimmed(),
            "1.5"
        );
        assert_eq!(Amount::ONE_ZON.to_zon_string_trimmed(), "1");
        assert_eq!(Amount::ZERO.to_zon_string_trimmed(), "0");
    }

    #[test]
    fn parse_roundtrip() {
        for s in ["0", "1", "1.5", "0.00000001", "123.45678901"] {
            let a = Amount::from_zon_str(s).unwrap();
            assert_eq!(Amount::from_zon_str(&a.to_zon_string()).unwrap(), a, "{s}");
        }
    }

    #[test]
    fn parse_exact_values() {
        assert_eq!(Amount::from_zon_str("1").unwrap().to_zeps(), 100_000_000);
        assert_eq!(Amount::from_zon_str("1.5").unwrap().to_zeps(), 150_000_000);
        assert_eq!(Amount::from_zon_str("0.00000001").unwrap().to_zeps(), 1);
        assert_eq!(Amount::from_zon_str("0.1").unwrap().to_zeps(), 10_000_000);
    }

    #[test]
    fn parser_is_strict() {
        // These must all be rejected.
        for bad in [
            "",
            " ",
            "-1",
            "+1",
            ".5",
            "1.",
            "1.000000001", // 9 decimals
            "1e5",
            "1_000",
            "abc",
            "1.2.3",
            "0x10",
            "1 000",
            "١٢٣",
        ] {
            assert!(
                Amount::from_zon_str(bad).is_err(),
                "should have rejected {bad:?}"
            );
        }
    }

    #[test]
    fn parser_rejects_above_cap() {
        assert!(Amount::from_zon_str("100000000").is_ok()); // exactly the cap
        assert!(Amount::from_zon_str("100000001").is_err());
        assert!(Amount::from_zon_str("99999999999999999999").is_err());
    }

    #[test]
    fn checked_arithmetic_does_not_wrap() {
        let max = Amount::from_zeps(u64::MAX);
        assert!(max.checked_add(Amount::ONE_ZEP).is_none());
        assert!(Amount::ZERO.checked_sub(Amount::ONE_ZEP).is_none());
        assert_eq!(Amount::ZERO.saturating_sub(Amount::ONE_ZEP), Amount::ZERO);
    }

    #[test]
    fn checked_sum_catches_cap_violation() {
        let half = Amount::from_zeps(TOTAL_SUPPLY_CAP.to_zeps() / 2);
        assert!(Amount::checked_sum([half, half]).is_ok());
        assert!(Amount::checked_sum([half, half, Amount::ONE_ZEP]).is_err());
        assert_eq!(Amount::checked_sum([]).unwrap(), Amount::ZERO);
    }

    #[test]
    fn checked_sum_catches_overflow_before_cap() {
        let huge = Amount::from_zeps(u64::MAX);
        assert!(Amount::checked_sum([huge, huge]).is_err());
    }

    #[test]
    fn json_uses_strings_not_numbers() {
        let a = Amount::from_zeps(10_000_000_000_000_000);
        let j = serde_json::to_string(&a).unwrap();
        assert_eq!(j, "\"10000000000000000\"");
        let back: Amount = serde_json::from_str(&j).unwrap();
        assert_eq!(back, a);
    }
}
