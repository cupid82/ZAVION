//! Bech32m — the address string encoding, implemented from scratch.
//!
//! # Why write this ourselves?
//!
//! Because an address encoding is *protocol*, not plumbing. Bitcoin Core, btcd,
//! and every serious implementation ship their own. And because the checksum is
//! one of the most elegant pieces of engineering in the whole space — it is
//! worth understanding rather than importing.
//!
//! # What problem does bech32m solve?
//!
//! A user types (or a phone OCRs, or a QR scanner reads) an address. If a single
//! character is wrong, the money is gone forever. We want an encoding where
//! *realistic* human errors are not merely detected with high probability, but
//! **provably always** detected.
//!
//! Base58Check (Bitcoin's original, still used for legacy addresses) uses a
//! truncated double-SHA256 as a checksum. That gives you ~2^-32 probability of
//! missing a random error, but **no guarantee at all** for the errors humans
//! actually make (transposing two characters, substituting one). Bech32m gives a
//! hard guarantee.
//!
//! # The mathematics — a BCH code over GF(32)
//!
//! Treat the address body as the coefficients of a polynomial over the finite
//! field GF(32) (32 elements — hence the 32-character alphabet). Append 6 more
//! symbols chosen so the whole polynomial is divisible by a fixed degree-6
//! *generator polynomial*. To verify: divide by the generator and check the
//! remainder is a known constant.
//!
//! The generator is chosen so the code has minimum Hamming distance 6, which
//! yields these guarantees for strings up to 90 characters:
//!
//! ```text
//!   * ANY 1, 2, 3 or 4 character substitution errors   -> ALWAYS detected
//!   * >= 5 substitutions                               -> missed w.p. < 2^-30
//!   * ANY single transposition / insertion / deletion  -> ALWAYS detected
//! ```
//!
//! `polymod()` below *is* that polynomial division, done with the standard
//! bit-twiddling trick: `chk` holds 6 GF(32) coefficients packed into 30 bits,
//! and the 5-entry `GENERATOR` table applies the reduction one bit at a time.
//!
//! # Why the alphabet excludes `1`, `b`, `i`, `o`
//!
//! Those are the four characters humans confuse with `l`, `6`, `1`, `0`. The
//! remaining 32 are unambiguous when handwritten and when read aloud.
//!
//! # bech32 vs bech32m — why the constant matters
//!
//! Original bech32 (BIP-173) XORs the checksum with `1`. A flaw was later found:
//! if the final data character is `p`, inserting or deleting `q` characters just
//! before it does not change the checksum. BIP-350 fixed this by changing the
//! constant to `0x2bc830a3`, and named the result **bech32m**. The two are
//! wire-incompatible on purpose — a bech32 string will fail bech32m validation.
//! Zavion uses bech32m only. There is no legacy to support.

use crate::error::Error;

/// The 32-character alphabet. Index = 5-bit value.
/// Deliberately excludes `1`, `b`, `i`, `o`.
const CHARSET: &[u8; 32] = b"qpzry9x8gf2tvdw0s3jn54khce6mua7l";

/// Reduction table for the degree-6 generator polynomial over GF(32).
const GENERATOR: [u32; 5] = [
    0x3b6a_57b2,
    0x2650_8e6d,
    0x1ea1_19fa,
    0x3d42_33dd,
    0x2a14_62b3,
];

/// BIP-350 bech32m checksum constant.
const BECH32M_CONST: u32 = 0x2bc8_30a3;

/// BIP-173 original-bech32 checksum constant.
///
/// Zavion never emits or accepts original bech32 — it exists here only so the
/// test suite can validate this BCH implementation against BIP-173's published
/// vectors as well as BIP-350's. Two independent vector sets over the same
/// `polymod` is a far stronger correctness argument than one.
#[cfg(test)]
const BECH32_CONST: u32 = 1;

/// Number of checksum characters appended to the data part.
const CHECKSUM_LEN: usize = 6;

/// BIP-173 caps the whole string at 90 characters so the error-detection
/// guarantees above hold. Zavion addresses are 63 characters, comfortably under.
const MAX_TOTAL_LEN: usize = 90;

/// GF(32) polynomial division. Returns the remainder.
///
/// `chk` packs six 5-bit coefficients into its low 30 bits. Each input symbol
/// shifts the polynomial left by one coefficient (`<< 5`) and XORs in the new
/// term; the five bits that fall off the top select which rows of `GENERATOR`
/// to XOR back in, performing the modular reduction.
fn polymod(values: &[u8]) -> u32 {
    let mut chk: u32 = 1;
    for v in values {
        let top = chk >> 25;
        chk = ((chk & 0x01ff_ffff) << 5) ^ (*v as u32);
        for (i, g) in GENERATOR.iter().enumerate() {
            if (top >> i) & 1 == 1 {
                chk ^= g;
            }
        }
    }
    chk
}

/// Fold the human-readable prefix into the checksum input.
///
/// The HRP is mixed in as high-bits-then-zero-then-low-bits so that the checksum
/// is bound to the prefix. This is what stops a `zon1…` address from being
/// silently accepted as a `tzon1…` (testnet) address — a real class of user
/// error that has cost people real money on other chains.
fn hrp_expand(hrp: &str) -> Vec<u8> {
    let mut v = Vec::with_capacity(hrp.len() * 2 + 1);
    for b in hrp.bytes() {
        v.push(b >> 5);
    }
    v.push(0);
    for b in hrp.bytes() {
        v.push(b & 31);
    }
    v
}

/// The BCH residue of a complete (data + checksum) symbol sequence.
///
/// A well-formed string has `residue == <the scheme's constant>`. Factoring this
/// out lets the tests check the *same* arithmetic against both BIP-173 and
/// BIP-350 vectors by comparing against a different constant.
fn residue(hrp: &str, values_with_checksum: &[u8]) -> u32 {
    let mut input = hrp_expand(hrp);
    input.extend_from_slice(values_with_checksum);
    polymod(&input)
}

/// Re-pack a bit stream from `from`-bit groups into `to`-bit groups.
///
/// Used for 8 -> 5 when encoding and 5 -> 8 when decoding.
///
/// SECURITY — the `pad == false` branch is a canonicity check, not an
/// optimisation. When decoding we must reject any string whose leftover padding
/// bits are non-zero, otherwise several distinct strings would decode to the
/// same address. That is address malleability: an exchange could credit deposits
/// under one spelling while the user watches another.
fn convert_bits(data: &[u8], from: u32, to: u32, pad: bool) -> Result<Vec<u8>, Error> {
    let mut acc: u32 = 0;
    let mut bits: u32 = 0;
    let mut ret = Vec::with_capacity((data.len() * from as usize) / to as usize + 1);
    let maxv: u32 = (1 << to) - 1;
    let max_acc: u32 = (1 << (from + to - 1)) - 1;

    for &value in data {
        let v = value as u32;
        if (v >> from) != 0 {
            return Err(Error::InvalidAddress(format!(
                "value {v} does not fit in {from} bits"
            )));
        }
        acc = ((acc << from) | v) & max_acc;
        bits += from;
        while bits >= to {
            bits -= to;
            ret.push(((acc >> bits) & maxv) as u8);
        }
    }

    if pad {
        if bits > 0 {
            ret.push(((acc << (to - bits)) & maxv) as u8);
        }
    } else if bits >= from || ((acc << (to - bits)) & maxv) != 0 {
        return Err(Error::InvalidAddress(
            "non-canonical: non-zero padding bits".into(),
        ));
    }
    Ok(ret)
}

/// Layer 1 — checksum and render a sequence of **5-bit groups** as a string.
///
/// The symmetric counterpart to [`decode_5bit`]. Addresses do not call this
/// directly; [`encode`] does, after packing bytes into 5-bit groups.
pub fn encode_5bit(hrp: &str, payload5: &[u8]) -> Result<String, Error> {
    if hrp.is_empty() {
        return Err(Error::InvalidAddress("empty hrp".into()));
    }
    // The HRP must be printable ASCII, and lowercase-only in our dialect.
    for b in hrp.bytes() {
        if !(33..=126).contains(&b) {
            return Err(Error::InvalidAddress("hrp has non-printable ascii".into()));
        }
        if b.is_ascii_uppercase() {
            return Err(Error::InvalidAddress("hrp must be lowercase".into()));
        }
    }
    for v in payload5 {
        if *v >= 32 {
            return Err(Error::InvalidAddress(format!("symbol {v} exceeds 5 bits")));
        }
    }

    // checksum = polymod(hrp_expand || payload || 6 zero symbols) ^ CONST
    let mut checksum_input = Vec::with_capacity(payload5.len() + CHECKSUM_LEN);
    checksum_input.extend_from_slice(payload5);
    checksum_input.extend_from_slice(&[0u8; CHECKSUM_LEN]);
    let poly = residue(hrp, &checksum_input) ^ BECH32M_CONST;

    let mut out = String::with_capacity(hrp.len() + 1 + payload5.len() + CHECKSUM_LEN);
    out.push_str(hrp);
    out.push('1'); // separator — legal precisely because `1` is not in CHARSET
    for v in payload5 {
        out.push(CHARSET[*v as usize] as char);
    }
    for i in 0..CHECKSUM_LEN {
        let idx = ((poly >> (5 * (5 - i))) & 31) as usize;
        out.push(CHARSET[idx] as char);
    }

    if out.len() > MAX_TOTAL_LEN {
        return Err(Error::InvalidAddress(format!(
            "encoded length {} exceeds {MAX_TOTAL_LEN}",
            out.len()
        )));
    }
    Ok(out)
}

/// Layer 2 — encode arbitrary `data` bytes under `hrp` as a bech32m string.
pub fn encode(hrp: &str, data: &[u8]) -> Result<String, Error> {
    let payload5 = convert_bits(data, 8, 5, true)?;
    encode_5bit(hrp, &payload5)
}

/// Layer 1 — decode and verify the checksum, returning the raw **5-bit groups**.
///
/// # Why this layer exists separately
///
/// bech32m is two specifications stacked on top of each other, and conflating
/// them is a classic implementation error:
///
/// ```text
///   Layer 2  bytes  <-> 5-bit groups     (base32 conversion + padding rules)
///   Layer 1  5-bit groups <-> string     (charset + BCH checksum)
/// ```
///
/// BIP-350's headline test vectors exercise **layer 1 only**. Several of them —
/// `abcdef1l7aum6echk45nj3s0wdvt2fg8x9yrzpqzd`, for instance — carry a number
/// of 5-bit groups that is *not* a whole number of bytes. They are perfectly
/// valid bech32m strings and simultaneously not valid encodings of any byte
/// string. A decoder that only exposes the fused operation cannot express that
/// distinction, will fail the official vectors, and — worse — its author will
/// be tempted to "fix" it by relaxing the padding rule, which reintroduces
/// address malleability.
///
/// Addresses go through [`decode`], which applies both layers.
pub fn decode_5bit(s: &str) -> Result<(String, Vec<u8>), Error> {
    let bad = |m: &str| Error::InvalidAddress(m.to_string());

    if s.len() > MAX_TOTAL_LEN {
        return Err(bad("string longer than 90 characters"));
    }

    // BIP-173 permits an all-uppercase form (for compact QR codes) but forbids
    // mixing, because the checksum is computed over the lowercase form.
    let has_lower = s.bytes().any(|b| b.is_ascii_lowercase());
    let has_upper = s.bytes().any(|b| b.is_ascii_uppercase());
    if has_lower && has_upper {
        return Err(bad("mixed case"));
    }
    let s_lower = s.to_ascii_lowercase();

    let sep = s_lower
        .rfind('1')
        .ok_or_else(|| bad("missing `1` separator"))?;
    if sep == 0 {
        return Err(bad("empty hrp"));
    }
    let (hrp, rest) = s_lower.split_at(sep);
    let data_part = &rest[1..]; // skip the separator itself

    // BIP-173: every HRP byte must be printable US-ASCII (33..=126). This is a
    // real check, not decoration — the official invalid-vector set includes
    // strings with a valid checksum but a space or DEL in the prefix.
    for b in hrp.bytes() {
        if !(33..=126).contains(&b) {
            return Err(bad("hrp contains a non-printable-ascii byte"));
        }
    }

    if data_part.len() < CHECKSUM_LEN {
        return Err(bad("data part shorter than the checksum"));
    }

    // Map characters to 5-bit values.
    let mut values = Vec::with_capacity(data_part.len());
    for c in data_part.bytes() {
        let idx = CHARSET
            .iter()
            .position(|x| *x == c)
            .ok_or_else(|| Error::InvalidAddress(format!("invalid character `{}`", c as char)))?;
        values.push(idx as u8);
    }

    // Verify: polymod(hrp_expand || values) must equal the bech32m constant.
    if residue(hrp, &values) != BECH32M_CONST {
        return Err(bad(
            "checksum mismatch (typo, or a bech32 string, not bech32m)",
        ));
    }

    values.truncate(values.len() - CHECKSUM_LEN);
    Ok((hrp.to_string(), values))
}

/// Layer 2 — decode a bech32m string all the way to **bytes**.
///
/// This is what addresses use. On top of [`decode_5bit`] it applies the base32
/// unpacking with `pad = false`, which enforces that the trailing bits are zero.
/// That rule is what makes the byte encoding canonical: exactly one string per
/// byte string, no exceptions.
pub fn decode(s: &str) -> Result<(String, Vec<u8>), Error> {
    let (hrp, values) = decode_5bit(s)?;
    let data = convert_bits(&values, 5, 8, false)?;
    Ok((hrp, data))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn roundtrip_arbitrary_payloads() {
        for len in 0..40usize {
            let data: Vec<u8> = (0..len).map(|i| (i * 7 + 3) as u8).collect();
            let s = encode("zon", &data).unwrap();
            let (hrp, back) = decode(&s).unwrap();
            assert_eq!(hrp, "zon");
            assert_eq!(back, data, "len {len}");
        }
    }

    /// Split a bech32-family string into (hrp, symbol values incl. checksum).
    fn split_symbols(s: &str) -> (String, Vec<u8>) {
        let s = s.to_ascii_lowercase();
        let sep = s.rfind('1').unwrap();
        let hrp = s[..sep].to_string();
        let vals = s[sep + 1..]
            .bytes()
            .map(|c| CHARSET.iter().position(|x| *x == c).unwrap() as u8)
            .collect();
        (hrp, vals)
    }

    #[test]
    fn encoder_reproduces_the_bip350_abcdef_vector_from_first_principles() {
        // The `abcdef` vector's payload is simply the charset in REVERSE order:
        // 32 symbols with values 31, 30, ... 0. Our encoder, given only that
        // description, must reproduce the published string exactly — checksum
        // characters and all. This ties the implementation to the spec without
        // trusting a copy-pasted constant.
        let rev: Vec<u8> = (0..32u8).rev().collect();
        assert_eq!(
            encode_5bit("abcdef", &rev).unwrap(),
            "abcdef1l7aum6echk45nj3s0wdvt2fg8x9yrzpqzd3ryx"
        );
        // And the BIP-173 counterpart uses the charset in FORWARD order.
        let fwd: Vec<u8> = (0..32u8).collect();
        let (hrp, vals) = split_symbols("abcdef1qpzry9x8gf2tvdw0s3jn54khce6mua7lmqqqxw");
        assert_eq!(&vals[..vals.len() - CHECKSUM_LEN], &fwd[..]);
        assert_eq!(residue(&hrp, &vals), BECH32_CONST);
    }

    #[test]
    fn polymod_is_correct_against_bip173_vectors_too() {
        // Independent corroboration: the SAME polymod/hrp_expand, checked
        // against BIP-173's published original-bech32 strings using const=1.
        // If these pass and the BIP-350 set passes, the BCH arithmetic is right.
        for v in [
            "A12UEL5L",
            "a12uel5l",
            "an83characterlonghumanreadablepartthatcontainsthenumber1andtheexcludedcharactersbio1tt5tgs",
            "abcdef1qpzry9x8gf2tvdw0s3jn54khce6mua7lmqqqxw",
            "split1checkupstagehandshakeupstreamerranterredcaperred2y9e3w",
            "?1ezyfcl",
        ] {
            let (hrp, vals) = split_symbols(v);
            assert_eq!(residue(&hrp, &vals), BECH32_CONST, "BIP-173 vector: {v}");
            // ...and the same string must NOT validate as bech32m.
            assert_ne!(residue(&hrp, &vals), BECH32M_CONST);
        }
    }

    #[test]
    fn bip350_official_valid_vectors() {
        // The complete BIP-350 valid list. These are LAYER 1 vectors: they
        // assert the checksum is correct, not that the payload is a whole
        // number of bytes — hence `decode_5bit`.
        for v in [
            "A1LQFN3A",
            "a1lqfn3a",
            "an83characterlonghumanreadablepartthatcontainsthetheexcludedcharactersbioandnumber11sg7hg6",
            "abcdef1l7aum6echk45nj3s0wdvt2fg8x9yrzpqzd3ryx",
            "11llllllllllllllllllllllllllllllllllllllllllllllllllllllllllllllllllllllllllllllllllludsr8",
            "split1checkupstagehandshakeupstreamerranterredcaperredlc445v",
            "?1v759aa",
        ] {
            assert!(decode_5bit(v).is_ok(), "should decode: {v}");
        }
    }

    #[test]
    fn bip350_official_invalid_vectors() {
        for v in [
            "\u{20}1xj0phk", // HRP character out of range (space)
            "\u{7F}1g6xzxy", // DEL in HRP
            "qyrz8wqd2c9m",  // no separator
            "1qyrz8wqd2c9m", // empty HRP
            "y1b0jsk6g",     // invalid data character `b`
            "lt1igcx5c0",    // invalid data character `i`
            "in1muywd",      // data part shorter than the checksum
            "mm1crxm3i",     // invalid character
            "M1VUXWEZ",      // bad checksum
            "16plkw9",       // empty HRP
        ] {
            assert!(decode_5bit(v).is_err(), "should have rejected: {v:?}");
        }
    }

    #[test]
    fn the_two_layers_are_genuinely_different() {
        // Construct (rather than remember) strings that are valid bech32m at
        // layer 1 but are not encodings of any byte string at layer 2.

        // (a) 3 symbols = 15 bits. 15 % 8 = 7 leftover bits, and 7 >= 5, which
        //     means an entire symbol's worth of data would be discarded.
        let s = encode_5bit("zon", &[1, 2, 3]).unwrap();
        let (hrp, groups) = decode_5bit(&s).expect("layer 1 must accept");
        assert_eq!(hrp, "zon");
        assert_eq!(groups, vec![1, 2, 3]);
        assert!(decode(&s).is_err(), "layer 2 must reject non-byte-aligned");

        // (b) 28 symbols = 140 bits = 17 bytes + 4 non-zero padding bits.
        let s = encode_5bit("zon", &[31u8; 28]).unwrap();
        assert!(decode_5bit(&s).is_ok(), "layer 1 must accept");
        assert!(decode(&s).is_err(), "layer 2 must reject dirty padding");

        // (c) ...whereas a byte-aligned payload passes both layers.
        let s = encode("zon", &[0xaa; 20]).unwrap();
        assert!(decode_5bit(&s).is_ok());
        assert_eq!(decode(&s).unwrap().1, vec![0xaa; 20]);
    }

    #[test]
    fn bech32_is_not_accepted_as_bech32m() {
        // "A12UEL5L" is a VALID original-bech32 (BIP-173) string.
        // Because bech32m XORs with a different constant it MUST be rejected.
        assert!(decode_5bit("A12UEL5L").is_err());
        assert!(decode_5bit("a12uel5l").is_err());
    }

    #[test]
    fn mixed_case_rejected() {
        let s = encode("zon", &[1, 2, 3]).unwrap();
        let mut mixed = s.clone();
        // Uppercase exactly one character in the data part.
        let pos = s.len() - 1;
        mixed.replace_range(pos..pos + 1, &s[pos..pos + 1].to_uppercase());
        if mixed != s {
            assert!(decode(&mixed).is_err(), "mixed case must be rejected");
        }
        // Uniform uppercase is legal.
        assert!(decode(&s.to_uppercase()).is_ok());
    }

    #[test]
    fn every_single_character_substitution_is_detected() {
        // This is the headline guarantee of the BCH code. Exhaustively verify it
        // for a real 63-character Zavion-shaped payload: 33 bytes of data.
        let data: Vec<u8> = (0..33u8).collect();
        let good = encode("zon", &data).unwrap();
        let sep = good.rfind('1').unwrap();
        let bytes = good.as_bytes().to_vec();

        let mut checked = 0;
        for pos in (sep + 1)..bytes.len() {
            for &c in CHARSET.iter() {
                if c == bytes[pos] {
                    continue;
                }
                let mut corrupt = bytes.clone();
                corrupt[pos] = c;
                let s = String::from_utf8(corrupt).unwrap();
                assert!(
                    decode(&s).is_err(),
                    "single substitution at {pos} slipped through: {s}"
                );
                checked += 1;
            }
        }
        assert!(checked > 1000, "expected a large sweep, did {checked}");
    }

    #[test]
    fn every_adjacent_transposition_is_detected() {
        let data: Vec<u8> = (0..33u8).collect();
        let good = encode("zon", &data).unwrap();
        let sep = good.rfind('1').unwrap();
        let bytes = good.as_bytes().to_vec();

        for pos in (sep + 1)..(bytes.len() - 1) {
            if bytes[pos] == bytes[pos + 1] {
                continue; // swapping equal characters is a no-op
            }
            let mut corrupt = bytes.clone();
            corrupt.swap(pos, pos + 1);
            let s = String::from_utf8(corrupt).unwrap();
            assert!(
                decode(&s).is_err(),
                "transposition at {pos} slipped through"
            );
        }
    }

    #[test]
    fn wrong_hrp_changes_checksum() {
        let data = [7u8; 33];
        let s = encode("zon", &data).unwrap();
        // Swap the prefix to the testnet one but keep the body: must fail.
        let body = &s[s.rfind('1').unwrap()..];
        let forged = format!("tzon{body}");
        assert!(decode(&forged).is_err());
    }

    #[test]
    fn non_canonical_padding_rejected() {
        // Build a string whose final 5-bit group has non-zero padding bits.
        // 33 bytes -> 53 groups of 5 bits = 265 bits, 1 bit of padding.
        let data = [0u8; 33];
        let good = encode("zon", &data).unwrap();
        let (_, back) = decode(&good).unwrap();
        assert_eq!(back.len(), 33);

        // Hand-craft: take the 5-bit values, set the last payload group's low
        // bit (the padding bit), and recompute a VALID checksum over it. The
        // checksum will pass but the padding check must still reject it.
        let sep = good.rfind('1').unwrap();
        let mut values: Vec<u8> = good[sep + 1..]
            .bytes()
            .map(|c| CHARSET.iter().position(|x| *x == c).unwrap() as u8)
            .collect();
        values.truncate(values.len() - CHECKSUM_LEN);
        let last = values.len() - 1;
        values[last] |= 1; // dirty the padding bit

        let mut ci = hrp_expand("zon");
        ci.extend_from_slice(&values);
        ci.extend_from_slice(&[0u8; CHECKSUM_LEN]);
        let poly = polymod(&ci) ^ BECH32M_CONST;

        let mut forged = String::from("zon1");
        for v in &values {
            forged.push(CHARSET[*v as usize] as char);
        }
        for i in 0..CHECKSUM_LEN {
            forged.push(CHARSET[((poly >> (5 * (5 - i))) & 31) as usize] as char);
        }

        let err = decode(&forged).unwrap_err();
        assert!(
            format!("{err}").contains("padding"),
            "expected a padding error, got: {err}"
        );
    }

    #[test]
    fn convert_bits_rejects_oversized_input_values() {
        assert!(convert_bits(&[32], 5, 8, false).is_err());
    }
}
