//! Error type for primitive parsing and arithmetic.
//!
//! DESIGN NOTE — why one flat error enum per crate?
//! Blockchain nodes must never `unwrap()` on data that came off the wire. Every
//! fallible conversion here returns `Result`, and the error enum is deliberately
//! *coarse* (one enum per crate, not per function) so that call sites can use
//! `?` freely without a tower of `From` impls. Fine-grained errors are a luxury
//! for libraries; consensus code mostly cares about "valid" vs "invalid".

use core::fmt;

/// Every way a primitive value can fail to be constructed.
#[derive(Debug, Clone, PartialEq, Eq, thiserror::Error)]
pub enum Error {
    #[error("invalid length: expected {expected} bytes, got {got}")]
    InvalidLength { expected: usize, got: usize },

    #[error("invalid hex string: {0}")]
    InvalidHex(String),

    #[error("invalid bech32m address: {0}")]
    InvalidAddress(String),

    #[error("unknown address version byte: {0}")]
    UnknownAddressVersion(u8),

    #[error("wrong address human-readable prefix: expected `{expected}`, got `{got}`")]
    WrongHrp { expected: String, got: String },

    #[error("arithmetic overflow in amount computation")]
    AmountOverflow,

    #[error("invalid amount `{0}`")]
    InvalidAmount(String),

    #[error("amount exceeds the Zavion total supply cap")]
    AmountAboveCap,

    #[error("invalid compact target encoding {0:#010x}: {1}")]
    InvalidCompactTarget(u32, &'static str),
}

/// Convenience alias used across this crate.
pub type Result<T> = core::result::Result<T, Error>;

impl Error {
    /// Helper for the very common "slice of the wrong size" case.
    pub(crate) fn len(expected: usize, got: usize) -> Self {
        Error::InvalidLength { expected, got }
    }
}

/// Used by `FromStr` impls that want to surface the underlying hex error text.
pub(crate) fn hex_err(e: impl fmt::Display) -> Error {
    Error::InvalidHex(e.to_string())
}
