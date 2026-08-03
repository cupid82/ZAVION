//! `Encode`/`Decode` for scalars and for the `zavion-primitives` value types.
//!
//! # Endianness
//!
//! Fixed-width integers are **little-endian**. Every CPU this will ever run on
//! is little-endian, so encode/decode is a `memcpy` rather than a byte shuffle.
//! Bitcoin chose LE for the same reason.
//!
//! The exception is [`U256`], which is **big-endian**, because a `U256` in this
//! system is always either a hash or a difficulty target, and hashes are
//! big-endian by universal convention. Mixing the two is confusing exactly once
//! and then it is in your consensus rules forever, so it is stated here loudly.

use std::io::Write;

use zavion_primitives::{Address, Amount, CompactTarget, Hash256, U256};

use crate::error::{Error, Result};
use crate::reader::Reader;
use crate::traits::{Decode, Encode, VarInt};

macro_rules! impl_fixed_int {
    ($t:ty, $len:expr, $read:ident) => {
        impl Encode for $t {
            fn encode<W: Write>(&self, w: &mut W) -> Result<()> {
                w.write_all(&self.to_le_bytes())?;
                Ok(())
            }
            fn encoded_len(&self) -> usize {
                $len
            }
        }
        impl Decode for $t {
            fn decode(r: &mut Reader<'_>) -> Result<Self> {
                r.$read()
            }
        }
    };
}

impl_fixed_int!(u8, 1, read_u8);
impl_fixed_int!(u16, 2, read_u16);
impl_fixed_int!(u32, 4, read_u32);
impl_fixed_int!(u64, 8, read_u64);

impl Encode for bool {
    fn encode<W: Write>(&self, w: &mut W) -> Result<()> {
        w.write_all(&[*self as u8])?;
        Ok(())
    }
    fn encoded_len(&self) -> usize {
        1
    }
}

impl Decode for bool {
    fn decode(r: &mut Reader<'_>) -> Result<Self> {
        r.read_bool()
    }
}

impl<const N: usize> Encode for [u8; N] {
    fn encode<W: Write>(&self, w: &mut W) -> Result<()> {
        w.write_all(self)?;
        Ok(())
    }
    fn encoded_len(&self) -> usize {
        N
    }
}

impl<const N: usize> Decode for [u8; N] {
    fn decode(r: &mut Reader<'_>) -> Result<Self> {
        r.read_array::<N>()
    }
}

// ---------------------------------------------------------------------------
// Primitive value types
// ---------------------------------------------------------------------------

impl Encode for Hash256 {
    fn encode<W: Write>(&self, w: &mut W) -> Result<()> {
        w.write_all(self.as_bytes())?;
        Ok(())
    }
    fn encoded_len(&self) -> usize {
        32
    }
}

impl Decode for Hash256 {
    fn decode(r: &mut Reader<'_>) -> Result<Self> {
        Ok(Hash256::new(r.read_array::<32>()?))
    }
}

impl Encode for U256 {
    fn encode<W: Write>(&self, w: &mut W) -> Result<()> {
        w.write_all(&self.to_be_bytes())?;
        Ok(())
    }
    fn encoded_len(&self) -> usize {
        32
    }
}

impl Decode for U256 {
    fn decode(r: &mut Reader<'_>) -> Result<Self> {
        Ok(U256::from_be_bytes(r.read_array::<32>()?))
    }
}

/// Addresses are 33 raw bytes on the wire: `version || payload`.
/// The bech32m string form is a *display* encoding and never appears in
/// consensus data — putting a 63-character string in every output would be
/// absurd, and it would make the encoding depend on which network you think you
/// are on.
impl Encode for Address {
    fn encode<W: Write>(&self, w: &mut W) -> Result<()> {
        w.write_all(&self.to_raw())?;
        Ok(())
    }
    fn encoded_len(&self) -> usize {
        33
    }
}

impl Decode for Address {
    fn decode(r: &mut Reader<'_>) -> Result<Self> {
        let raw = r.read_array::<33>()?;
        Address::from_raw(&raw).map_err(Error::Primitive)
    }
}

/// Amounts are varint-encoded.
///
/// Most amounts in a real block are small, and a varint saves 4 bytes on a
/// typical value. The cost is that decoding must re-check the supply cap —
/// which we would have to do anyway, since an `Amount` off the wire is
/// untrusted input.
impl Encode for Amount {
    fn encode<W: Write>(&self, w: &mut W) -> Result<()> {
        VarInt(self.to_zeps()).encode(w)
    }
    fn encoded_len(&self) -> usize {
        VarInt(self.to_zeps()).encoded_len()
    }
}

impl Decode for Amount {
    fn decode(r: &mut Reader<'_>) -> Result<Self> {
        let zeps = VarInt::decode(r)?.0;
        let amount = Amount::from_zeps(zeps);
        // Reject impossible money at the parsing boundary, so no downstream
        // code ever has to reason about an Amount above the supply cap.
        if !amount.is_within_cap() {
            return Err(Error::InvalidValue {
                type_name: "Amount",
                reason: format!("{zeps} zeps exceeds the total supply cap"),
            });
        }
        Ok(amount)
    }
}

/// The packed difficulty target is a fixed 4 bytes — it lives in the block
/// header, which is hashed on every mining attempt, so it must be fixed-width
/// for the header to have a fixed size.
impl Encode for CompactTarget {
    fn encode<W: Write>(&self, w: &mut W) -> Result<()> {
        self.to_u32().encode(w)
    }
    fn encoded_len(&self) -> usize {
        4
    }
}

impl Decode for CompactTarget {
    fn decode(r: &mut Reader<'_>) -> Result<Self> {
        Ok(CompactTarget::from_u32(r.read_u32()?))
    }
}

/// Strings are `varint(len) || UTF-8`, capped at 1 KiB.
///
/// Strings barely belong in consensus data at all — they are for RPC. The cap
/// exists so that if one ever does appear in a P2P message (a user agent, say)
/// it cannot be used to make us allocate.
pub const MAX_STRING_LEN: usize = 1024;

impl Encode for String {
    fn encode<W: Write>(&self, w: &mut W) -> Result<()> {
        crate::traits::encode_bytes(self.as_bytes(), w)
    }
}

impl Decode for String {
    fn decode(r: &mut Reader<'_>) -> Result<Self> {
        let bytes = crate::traits::decode_bytes(r, MAX_STRING_LEN)?;
        core::str::from_utf8(bytes)
            .map(|s| s.to_string())
            .map_err(|_| Error::InvalidUtf8)
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::traits::{decode_vec, encode_vec};

    fn roundtrip<T: Encode + Decode + PartialEq + core::fmt::Debug>(v: T) {
        let bytes = v.to_vec();
        assert_eq!(bytes.len(), v.encoded_len(), "encoded_len disagrees");
        let back = T::from_bytes(&bytes).expect("decode");
        assert_eq!(back, v);
    }

    #[test]
    fn scalars_roundtrip() {
        roundtrip(0u8);
        roundtrip(255u8);
        roundtrip(0xabcdu16);
        roundtrip(0xdeadbeefu32);
        roundtrip(0x0123456789abcdefu64);
        roundtrip(true);
        roundtrip(false);
        roundtrip([7u8; 32]);
    }

    #[test]
    fn integers_are_little_endian() {
        assert_eq!(0x0102u16.to_vec(), vec![0x02, 0x01]);
        assert_eq!(0x01020304u32.to_vec(), vec![0x04, 0x03, 0x02, 0x01]);
    }

    #[test]
    fn u256_is_big_endian_unlike_the_scalars() {
        let v = U256::from_u64(1);
        let bytes = v.to_vec();
        assert_eq!(bytes.len(), 32);
        assert_eq!(bytes[31], 1, "U256 must be big-endian");
        assert_eq!(bytes[0], 0);
        roundtrip(v);
    }

    #[test]
    fn primitives_roundtrip() {
        roundtrip(Hash256::new([0x5a; 32]));
        roundtrip(U256::MAX);
        roundtrip(Address::from_pubkey_hash([3u8; 32]));
        roundtrip(Address::contract([4u8; 32]));
        roundtrip(Amount::from_zeps(0));
        roundtrip(Amount::from_zeps(1));
        roundtrip(Amount::ONE_ZON);
        roundtrip(zavion_primitives::TOTAL_SUPPLY_CAP);
        roundtrip(CompactTarget::from_u32(0x1d00ffff));
        roundtrip("hello zavion".to_string());
        roundtrip(String::new());
    }

    #[test]
    fn header_sized_fields_are_fixed_width() {
        // Anything in a block header must have a constant encoded size, or the
        // header itself would be variable-length.
        assert_eq!(Hash256::new([0; 32]).encoded_len(), 32);
        assert_eq!(CompactTarget::from_u32(0).encoded_len(), 4);
        assert_eq!(CompactTarget::from_u32(u32::MAX).encoded_len(), 4);
        assert_eq!(0u64.encoded_len(), 8);
        assert_eq!(u64::MAX.encoded_len(), 8);
    }

    #[test]
    fn amount_is_variable_width_and_saves_space() {
        assert_eq!(Amount::from_zeps(1).encoded_len(), 1);
        assert!(Amount::ONE_ZON.encoded_len() < 8, "varint should beat u64");
    }

    #[test]
    fn amount_above_supply_cap_is_rejected_at_the_parsing_boundary() {
        // Hand-craft a varint encoding of u64::MAX zeps.
        let mut bytes = Vec::new();
        VarInt(u64::MAX).encode(&mut bytes).unwrap();
        assert!(matches!(
            Amount::from_bytes(&bytes),
            Err(Error::InvalidValue { .. })
        ));
    }

    #[test]
    fn unknown_address_version_is_rejected() {
        let mut raw = [0u8; 33];
        raw[0] = 200; // not a version we know
        assert!(matches!(
            Address::from_bytes(&raw),
            Err(Error::Primitive(_))
        ));
    }

    #[test]
    fn trailing_bytes_are_rejected() {
        let mut bytes = Hash256::new([1; 32]).to_vec();
        bytes.push(0x00); // one junk byte
        assert!(matches!(
            Hash256::from_bytes(&bytes),
            Err(Error::TrailingBytes { trailing: 1 })
        ));
    }

    #[test]
    fn truncated_input_is_rejected() {
        let bytes = Hash256::new([1; 32]).to_vec();
        assert!(Hash256::from_bytes(&bytes[..31]).is_err());
    }

    #[test]
    fn invalid_utf8_string_is_rejected() {
        let mut bytes = Vec::new();
        crate::traits::encode_bytes(&[0xff, 0xfe], &mut bytes).unwrap();
        assert!(matches!(
            String::from_bytes(&bytes),
            Err(Error::InvalidUtf8)
        ));
    }

    #[test]
    fn vectors_roundtrip_and_are_bounded() {
        let items: Vec<u32> = (0..100).collect();
        let mut bytes = Vec::new();
        encode_vec(&items, &mut bytes).unwrap();

        let mut r = Reader::new(&bytes);
        let back: Vec<u32> = decode_vec(&mut r, 1000, 4).unwrap();
        assert_eq!(back, items);
        assert!(r.is_empty());

        // Same bytes, but with a limit below the declared count.
        let mut r = Reader::new(&bytes);
        assert!(matches!(
            decode_vec::<u32>(&mut r, 50, 4),
            Err(Error::LimitExceeded {
                limit: 50,
                got: 100
            })
        ));
    }

    #[test]
    fn allocation_bomb_is_refused() {
        // "I am sending you 2^64-1 hashes" in ten bytes.
        let mut bytes = Vec::new();
        VarInt(u64::MAX).encode(&mut bytes).unwrap();
        let mut r = Reader::new(&bytes);
        let err = decode_vec::<Hash256>(&mut r, 1_000_000, 32).unwrap_err();
        assert!(matches!(err, Error::LimitExceeded { .. }), "got {err:?}");

        // And a length that passes the limit but cannot possibly fit.
        let mut bytes = Vec::new();
        VarInt(500_000).encode(&mut bytes).unwrap();
        let mut r = Reader::new(&bytes);
        let err = decode_vec::<Hash256>(&mut r, 1_000_000, 32).unwrap_err();
        assert!(
            matches!(err, Error::ImplausibleLength { .. }),
            "got {err:?}"
        );
    }

    #[test]
    fn encoding_is_deterministic() {
        // The whole point: the same value always produces the same bytes, so
        // that hash(value) is well defined.
        let a = Address::from_pubkey_hash([9u8; 32]);
        for _ in 0..100 {
            assert_eq!(a.to_vec(), a.to_vec());
        }
    }
}
