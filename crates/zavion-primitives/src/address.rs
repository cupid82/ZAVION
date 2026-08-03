//! `Address` — who owns what on the Zavion Network.
//!
//! ```text
//!    ed25519 public key (32 bytes)
//!               │
//!               ▼
//!    tagged_hash("Zavion/Address/V0", pk)     <- done in zavion-crypto
//!               │
//!               ▼
//!    payload: 32 bytes            version: 1 byte
//!               └────────────┬───────────────┘
//!                            ▼
//!                  bech32m(hrp="zon", v||payload)
//!                            ▼
//!    zon1qqqsyqcyq5rqwzqfpg9scrgwpugpzysnzs23v9ccrydpk8qarc0jqxxxxxx
//!    └┬┘└┬┘└──────────────────────┬─────────────────────┘└───┬───┘
//!    hrp sep            53 data characters                checksum
//! ```
//!
//! # Why hash the public key at all? Why not use the key as the address?
//!
//! Solana does use the raw 32-byte Ed25519 public key as the address. It is
//! simpler and saves a hash. We hash anyway, for three reasons:
//!
//! 1. **Post-quantum hedge.** Shor's algorithm breaks Ed25519 (it breaks all
//!    discrete-log crypto). It does *not* break a hash preimage — Grover only
//!    gives a quadratic speedup, so a 256-bit hash still has 128-bit security.
//!    If your public key is never revealed until you spend, a quantum adversary
//!    cannot compute your private key from a *hashed* address. Coins that have
//!    never been spent from stay safe. This is why Satoshi hashed keys in 2009
//!    and it is still the single best argument for it.
//! 2. **Uniform address space.** Contract addresses, multisig addresses and
//!    key addresses are all "32 bytes + a version". A contract has no public
//!    key, so an address space defined as "a public key" cannot represent one
//!    without a special case.
//! 3. **Key rotation.** The address is a commitment to a *spending condition*,
//!    not to one specific key. Version bytes let us add new conditions later
//!    without changing the address format.
//!
//! # Why 32 bytes and not 20?
//!
//! Bitcoin uses RIPEMD160(SHA256(pk)) — 160 bits. Ethereum uses the low 20 bytes
//! of Keccak256(pk) — also 160 bits. 160 bits gives only **80-bit collision
//! resistance** under the birthday bound. That was a reasonable trade in 2009
//! when every byte of an address was precious; today 2^80 work is within reach
//! of a well-funded adversary, and it has already produced real attacks on
//! Ethereum's `CREATE2` address space. 32 bytes gives 128-bit collision
//! resistance. The cost is 12 extra bytes per output. We pay it.
//!
//! # Versioning
//!
//! The version byte is *inside* the checksummed payload, so an old client
//! cannot mistake a v1 address for a v0 one — it will decode the version, not
//! recognise it, and refuse. Compare with Bitcoin's segwit versioning, which
//! achieves the same thing.

use core::fmt;
use core::str::FromStr;

use serde::{Deserialize, Deserializer, Serialize, Serializer};

use crate::bech32m;
use crate::error::{Error, Result};

/// Human-readable prefix for Zavion mainnet addresses.
pub const HRP_MAINNET: &str = "zon";
/// Human-readable prefix for the public testnet.
pub const HRP_TESTNET: &str = "tzon";
/// Human-readable prefix for local development chains.
pub const HRP_DEVNET: &str = "rzon";

/// Address version bytes.
///
/// Kept as plain constants rather than an enum so that *decoding* an unknown
/// future version is a clean, explicit error rather than an enum-conversion
/// panic. Forward compatibility is a protocol concern.
pub mod version {
    /// v0 — pays to the hash of a single Ed25519 public key.
    pub const P2PK_ED25519: u8 = 0;
    /// v1 — a smart-contract account (no public key exists).
    pub const CONTRACT: u8 = 1;
    /// v2 — reserved for a future multisig / threshold scheme.
    pub const MULTISIG: u8 = 2;
}

/// The size of the encoded payload: 1 version byte + 32 payload bytes.
const RAW_LEN: usize = 33;

/// A Zavion account identifier.
#[derive(Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub struct Address {
    version: u8,
    payload: [u8; 32],
}

impl Address {
    /// The provably-unspendable burn address: version 0, all-zero payload.
    ///
    /// Spending from it would require finding a public key that hashes to 32
    /// zero bytes — a preimage attack on SHA-256. Coins sent here are gone.
    pub const BURN: Address = Address {
        version: version::P2PK_ED25519,
        payload: [0u8; 32],
    };

    /// Construct from a version and a 32-byte payload.
    ///
    /// Rejects unknown versions so that an unknown version can never be
    /// *constructed* internally — only decoded and explicitly handled.
    pub fn new(version: u8, payload: [u8; 32]) -> Result<Self> {
        if !Self::is_known_version(version) {
            return Err(Error::UnknownAddressVersion(version));
        }
        Ok(Address { version, payload })
    }

    /// Standard key address (version 0).
    pub const fn from_pubkey_hash(payload: [u8; 32]) -> Self {
        Address {
            version: version::P2PK_ED25519,
            payload,
        }
    }

    /// Contract address (version 1).
    pub const fn contract(payload: [u8; 32]) -> Self {
        Address {
            version: version::CONTRACT,
            payload,
        }
    }

    fn is_known_version(v: u8) -> bool {
        matches!(
            v,
            version::P2PK_ED25519 | version::CONTRACT | version::MULTISIG
        )
    }

    #[inline]
    pub const fn version(&self) -> u8 {
        self.version
    }

    #[inline]
    pub const fn payload(&self) -> &[u8; 32] {
        &self.payload
    }

    #[inline]
    pub fn is_contract(&self) -> bool {
        self.version == version::CONTRACT
    }

    /// The 33 raw bytes that go into bech32m (and into consensus encoding).
    pub fn to_raw(&self) -> [u8; RAW_LEN] {
        let mut out = [0u8; RAW_LEN];
        out[0] = self.version;
        out[1..].copy_from_slice(&self.payload);
        out
    }

    pub fn from_raw(raw: &[u8]) -> Result<Self> {
        if raw.len() != RAW_LEN {
            return Err(Error::len(RAW_LEN, raw.len()));
        }
        let mut payload = [0u8; 32];
        payload.copy_from_slice(&raw[1..]);
        Address::new(raw[0], payload)
    }

    /// Render as a bech32m string with an explicit network prefix.
    ///
    /// NAMING: deliberately *not* called `encode`. An `Address` has two
    /// encodings — this human-facing string, and the 33-byte consensus form in
    /// `zavion-codec`. A method called `encode` would silently shadow the
    /// `Encode` trait, and "which encode?" is a question that must never have
    /// an ambiguous answer in code that decides who owns money.
    pub fn to_bech32(&self, hrp: &str) -> String {
        bech32m::encode(hrp, &self.to_raw())
            // Cannot fail: hrp is a compile-time constant and the payload is a
            // fixed 33 bytes, well under the 90-character limit.
            .expect("address encoding is infallible for fixed-size payloads")
    }

    /// Decode, requiring a specific network prefix.
    ///
    /// SECURITY: always pass the prefix of the network you are actually on.
    /// Accepting any prefix is how users send mainnet funds to a testnet
    /// address they pasted from a tutorial.
    pub fn from_bech32(s: &str, expected_hrp: &str) -> Result<Self> {
        let (hrp, data) = bech32m::decode(s)?;
        if hrp != expected_hrp {
            return Err(Error::WrongHrp {
                expected: expected_hrp.to_string(),
                got: hrp,
            });
        }
        Address::from_raw(&data)
    }

    /// Shorthand for mainnet.
    pub fn to_mainnet_string(&self) -> String {
        self.to_bech32(HRP_MAINNET)
    }

    /// Abbreviated form for UI: `zon1qqqs…xxxxxx`.
    pub fn short(&self, hrp: &str) -> String {
        let s = self.to_bech32(hrp);
        let n = s.len();
        format!("{}…{}", &s[..hrp.len() + 5], &s[n - 6..])
    }
}

impl fmt::Display for Address {
    /// Defaults to mainnet. Anything network-aware must call `encode()`.
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str(&self.to_bech32(HRP_MAINNET))
    }
}

impl fmt::Debug for Address {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(
            f,
            "Address(v{}, {})",
            self.version,
            self.to_bech32(HRP_MAINNET)
        )
    }
}

impl FromStr for Address {
    type Err = Error;
    /// Parses a *mainnet* address. Use [`Address::from_bech32`] for other networks.
    fn from_str(s: &str) -> Result<Self> {
        Address::from_bech32(s, HRP_MAINNET)
    }
}

impl Serialize for Address {
    fn serialize<S: Serializer>(&self, s: S) -> core::result::Result<S::Ok, S::Error> {
        s.serialize_str(&self.to_bech32(HRP_MAINNET))
    }
}

impl<'de> Deserialize<'de> for Address {
    fn deserialize<D: Deserializer<'de>>(d: D) -> core::result::Result<Self, D::Error> {
        let s = String::deserialize(d)?;
        Address::from_bech32(&s, HRP_MAINNET).map_err(serde::de::Error::custom)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn addr(seed: u8) -> Address {
        Address::from_pubkey_hash([seed; 32])
    }

    #[test]
    fn roundtrip_mainnet() {
        let a = addr(0xab);
        let s = a.to_bech32(HRP_MAINNET);
        assert!(s.starts_with("zon1"), "got {s}");
        assert_eq!(Address::from_bech32(&s, HRP_MAINNET).unwrap(), a);
    }

    #[test]
    fn address_length_is_63_characters() {
        // hrp(3) + sep(1) + ceil(33*8/5)=53 data + 6 checksum = 63
        let s = addr(1).to_bech32(HRP_MAINNET);
        assert_eq!(s.len(), 63, "{s}");
    }

    #[test]
    fn networks_are_not_interchangeable() {
        let a = addr(9);
        let main = a.to_bech32(HRP_MAINNET);
        let test = a.to_bech32(HRP_TESTNET);
        assert_ne!(main, test);

        // A mainnet string must not decode as testnet, and vice versa.
        assert!(Address::from_bech32(&main, HRP_TESTNET).is_err());
        assert!(Address::from_bech32(&test, HRP_MAINNET).is_err());

        // Even the *body* differs, because the hrp is folded into the checksum.
        assert!(matches!(
            Address::from_bech32(&main, HRP_TESTNET),
            Err(Error::InvalidAddress(_)) | Err(Error::WrongHrp { .. })
        ));
    }

    #[test]
    fn unknown_version_is_rejected_on_decode() {
        // Hand-encode version 99, which we do not recognise.
        let mut raw = [0u8; RAW_LEN];
        raw[0] = 99;
        let s = bech32m::encode(HRP_MAINNET, &raw).unwrap();
        match Address::from_bech32(&s, HRP_MAINNET) {
            Err(Error::UnknownAddressVersion(99)) => {}
            other => panic!("expected UnknownAddressVersion(99), got {other:?}"),
        }
    }

    #[test]
    fn known_versions_construct() {
        assert!(Address::new(version::P2PK_ED25519, [0; 32]).is_ok());
        assert!(Address::new(version::CONTRACT, [0; 32]).is_ok());
        assert!(Address::new(version::MULTISIG, [0; 32]).is_ok());
        assert!(Address::new(3, [0; 32]).is_err());
    }

    #[test]
    fn versions_produce_different_addresses_for_same_payload() {
        let key = Address::from_pubkey_hash([5; 32]);
        let contract = Address::contract([5; 32]);
        assert_ne!(key, contract);
        assert_ne!(key.to_bech32(HRP_MAINNET), contract.to_bech32(HRP_MAINNET));
        assert!(contract.is_contract());
        assert!(!key.is_contract());
    }

    #[test]
    fn single_typo_never_decodes() {
        // The property the whole encoding exists to provide.
        let s = addr(0x5c).to_bech32(HRP_MAINNET);
        let bytes = s.as_bytes();
        let charset = b"qpzry9x8gf2tvdw0s3jn54khce6mua7l";
        let sep = s.rfind('1').unwrap();
        for pos in (sep + 1)..bytes.len() {
            for &c in charset.iter() {
                if c == bytes[pos] {
                    continue;
                }
                let mut v = bytes.to_vec();
                v[pos] = c;
                let corrupt = String::from_utf8(v).unwrap();
                assert!(
                    Address::from_bech32(&corrupt, HRP_MAINNET).is_err(),
                    "typo at {pos} decoded successfully: {corrupt}"
                );
            }
        }
    }

    #[test]
    fn raw_roundtrip() {
        let a = addr(0x11);
        assert_eq!(Address::from_raw(&a.to_raw()).unwrap(), a);
        assert!(Address::from_raw(&[0u8; 32]).is_err()); // too short
        assert!(Address::from_raw(&[0u8; 34]).is_err()); // too long
    }

    #[test]
    fn burn_address_is_stable() {
        let s = Address::BURN.to_bech32(HRP_MAINNET);
        assert_eq!(s.len(), 63);
        assert_eq!(
            Address::from_bech32(&s, HRP_MAINNET).unwrap(),
            Address::BURN
        );
    }

    #[test]
    fn json_roundtrip() {
        let a = addr(0x77);
        let j = serde_json::to_string(&a).unwrap();
        assert!(j.starts_with("\"zon1"));
        assert_eq!(serde_json::from_str::<Address>(&j).unwrap(), a);
    }

    #[test]
    fn short_form_is_readable() {
        let s = addr(3).short(HRP_MAINNET);
        assert!(s.contains('…'));
        assert!(s.starts_with("zon1"));
    }
}
