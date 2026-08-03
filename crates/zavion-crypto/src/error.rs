//! Cryptography errors.
//!
//! # A note on what these errors deliberately do NOT say
//!
//! [`Error::KeystoreDecryptionFailed`] does not distinguish "wrong password"
//! from "corrupt file" from "tampered metadata". That is intentional. An error
//! that reports *why* decryption failed is an oracle: feed it modified
//! ciphertexts, watch which ones fail differently, and learn about the key.
//! AEAD decryption has exactly one failure mode by design, and this enum
//! preserves that.

/// Anything that can go wrong in `zavion-crypto`.
#[derive(Debug, Clone, PartialEq, Eq, thiserror::Error)]
pub enum Error {
    #[error("invalid key length: expected {expected} bytes, got {got}")]
    InvalidKeyLength { expected: usize, got: usize },

    #[error("invalid Ed25519 public key: not a valid curve point")]
    InvalidPublicKey,

    #[error("invalid signature encoding")]
    InvalidSignature,

    #[error("signature verification failed")]
    VerificationFailed,

    #[error("keystore decryption failed (wrong password, or the file was altered)")]
    KeystoreDecryptionFailed,

    #[error("unsupported keystore version {0}")]
    UnsupportedKeystoreVersion(u32),

    #[error("malformed keystore: {0}")]
    MalformedKeystore(String),

    #[error("key derivation failed: {0}")]
    KdfFailed(String),

    #[error("invalid hex: {0}")]
    InvalidHex(String),

    #[error("{0}")]
    Primitive(#[from] zavion_primitives::Error),
}

pub type Result<T> = core::result::Result<T, Error>;
