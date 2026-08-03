//! Decoding errors.
//!
//! Every variant here represents *malformed input from an untrusted peer*. None
//! of them should ever panic, and none should ever be `unwrap()`ed by a caller
//! handling network data.

/// A serialization or deserialization failure.
#[derive(Debug, Clone, PartialEq, Eq, thiserror::Error)]
pub enum Error {
    #[error("unexpected end of input: needed {needed} more bytes, {available} available")]
    UnexpectedEof { needed: usize, available: usize },

    #[error("{trailing} trailing bytes after a complete value")]
    TrailingBytes { trailing: usize },

    #[error("non-canonical varint: value could be encoded in fewer bytes")]
    NonCanonicalVarInt,

    #[error("varint longer than 10 bytes")]
    VarIntTooLong,

    #[error("varint overflows u64")]
    VarIntOverflow,

    #[error("collection length {got} exceeds the limit of {limit}")]
    LimitExceeded { limit: usize, got: usize },

    #[error("declared length {declared} exceeds the {remaining} bytes remaining")]
    ImplausibleLength { declared: usize, remaining: usize },

    #[error("non-canonical bool: expected 0x00 or 0x01, got {0:#04x}")]
    InvalidBool(u8),

    #[error("invalid UTF-8 in string field")]
    InvalidUtf8,

    #[error("invalid value for {type_name}: {reason}")]
    InvalidValue {
        type_name: &'static str,
        reason: String,
    },

    #[error("primitive decode error: {0}")]
    Primitive(#[from] zavion_primitives::Error),

    #[error("i/o error: {0}")]
    Io(String),
}

impl From<std::io::Error> for Error {
    fn from(e: std::io::Error) -> Self {
        Error::Io(e.to_string())
    }
}

pub type Result<T> = core::result::Result<T, Error>;
