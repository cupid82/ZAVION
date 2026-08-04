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
//!
//! The BIP-39 variants observe a related rule for a different reason: they
//! carry a *position*, never a word. An error is the most likely thing in a
//! wallet to be logged, screenshotted, or pasted into a support ticket, and a
//! message reading "`sausage` is not a valid word" has just published one
//! twenty-fourth of somebody's seed phrase — plus its exact position, which is
//! the harder half of the problem. [`Error::ChecksumMismatch`] carries nothing
//! at all: by the time it fires, every word was individually valid, so anything
//! specific it could say would be a fact about the secret.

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

    #[error("not enough bits: {words} words need {need} bits, buffer holds {have}")]
    NotEnoughBits {
        need: usize,
        have: usize,
        words: usize,
    },

    #[error("word index {index} at position {position} is out of range (max 2047)")]
    WordIndexOutOfRange { position: usize, index: u16 },

    #[error("unsupported mnemonic length: {words} words (expected 12, 15, 18, 21 or 24)")]
    UnsupportedWordCount { words: usize },

    #[error("unsupported entropy length: {bytes} bytes (expected 16, 20, 24, 28 or 32)")]
    UnsupportedEntropyLength { bytes: usize },

    /// The word itself is **never** included. See the note above.
    #[error("the word at position {position} (0-based) is not in the BIP-39 English wordlist")]
    UnknownWord { position: usize },

    #[error("mnemonic checksum is invalid: a word is wrong, or the words are out of order")]
    ChecksumMismatch,

    #[error("{0}")]
    Primitive(#[from] zavion_primitives::Error),
}

pub type Result<T> = core::result::Result<T, Error>;
