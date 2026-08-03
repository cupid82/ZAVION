//! Ed25519 key material and address derivation.
//!
//! # Why Ed25519 and not secp256k1 (Bitcoin/Ethereum) or BLS?
//!
//! | Property | Ed25519 | secp256k1 ECDSA | BLS12-381 |
//! |---|---|---|---|
//! | Signature size | 64 B | 64–72 B (DER) | 48 B |
//! | Public key | 32 B | 33 B compressed | 48 B |
//! | Verify speed | fast | fast | slow (pairings) |
//! | Batch verify | yes, ~2x | no | yes |
//! | Aggregation | no | no | **yes** |
//! | Nonce generation | **deterministic** | random (RFC 6979 optional) | n/a |
//! | Malleability | none | **yes** (s / -s) | none |
//!
//! Two of those rows decide it for us:
//!
//! **Deterministic nonces.** ECDSA needs a random `k` per signature. Reuse `k`
//! across two signatures and *anyone* can algebraically recover your private
//! key. This is not a theoretical footgun — it broke the Sony PlayStation 3
//! signing key in 2010, and it has drained Bitcoin wallets whose RNG was weak
//! on Android. Ed25519 derives its nonce as a hash of the private key and the
//! message: there is no RNG at signing time, so there is no RNG to get wrong.
//!
//! **No malleability.** For any valid ECDSA signature `(r, s)`, the pair
//! `(r, -s mod n)` is also valid. Two signatures, same key, same message —
//! so two distinct valid encodings of one transaction, and therefore two txids.
//! This was a major component of Bitcoin's transaction-malleability problem.
//! Ed25519 signatures are canonical when verified strictly.
//!
//! BLS is the right choice for a proof-of-stake chain that must aggregate
//! thousands of validator signatures into one — that is precisely why Ethereum's
//! consensus layer uses it. When Zavion reaches its PoS milestone we will add
//! BLS *for validator attestations* while keeping Ed25519 for user
//! transactions, exactly as Ethereum does.
//!
//! # Address derivation
//!
//! ```text
//!   seed (32 random bytes)
//!     │  Ed25519 key expansion (SHA-512 + clamping)
//!     ▼
//!   scalar + prefix ──► public key A = [scalar]B      (32 bytes)
//!     │
//!     ▼
//!   payload = tagged(ADDRESS, A)                      (32 bytes)
//!     │
//!     ▼
//!   Address { version: 0, payload }  ──►  zon1...
//! ```

use core::fmt;

use ed25519_dalek::{SigningKey, VerifyingKey};
use rand::rngs::OsRng;
use zavion_primitives::Address;
use zeroize::Zeroizing;

use crate::error::{Error, Result};
use crate::hash::tags;

/// An Ed25519 private key, plus its cached public key.
///
/// # Handling
///
/// * The seed lives in a [`Zeroizing`] buffer, so it is wiped when dropped.
///   That is a real mitigation against a later heap dump or a swapped page, not
///   a magic shield — a debugger attached to a running process still wins.
/// * [`fmt::Debug`] is implemented by hand to print `<redacted>`. Deriving
///   `Debug` on key material is how private keys end up in log aggregators.
/// * There is no `Clone`. Copying secrets should be a conscious act; use
///   [`SecretKey::from_seed`] with an explicitly obtained seed if you need one.
pub struct SecretKey {
    /// The 32-byte Ed25519 seed. Everything else derives from this.
    seed: Zeroizing<[u8; 32]>,
    /// Cached so signing does not have to re-derive it. Public, so not secret.
    public: PublicKey,
}

impl SecretKey {
    pub const SEED_LEN: usize = 32;

    /// Generate a fresh key from the operating system's CSPRNG.
    ///
    /// `OsRng` reads `getrandom(2)` / `BCryptGenRandom` — the kernel entropy
    /// pool. Never generate keys from `rand::thread_rng()` seeded by time, and
    /// never from a userspace PRNG whose state can be guessed.
    pub fn generate() -> Self {
        let signing = SigningKey::generate(&mut OsRng);
        let seed = Zeroizing::new(signing.to_bytes());
        let public = PublicKey(signing.verifying_key());
        SecretKey { seed, public }
    }

    /// Rebuild from a known 32-byte seed (from a keystore, or a test vector).
    pub fn from_seed(seed: [u8; 32]) -> Self {
        let signing = SigningKey::from_bytes(&seed);
        let public = PublicKey(signing.verifying_key());
        SecretKey {
            seed: Zeroizing::new(seed),
            public,
        }
    }

    pub fn from_slice(bytes: &[u8]) -> Result<Self> {
        if bytes.len() != Self::SEED_LEN {
            return Err(Error::InvalidKeyLength {
                expected: Self::SEED_LEN,
                got: bytes.len(),
            });
        }
        let mut seed = [0u8; 32];
        seed.copy_from_slice(bytes);
        Ok(Self::from_seed(seed))
    }

    /// Expose the raw seed.
    ///
    /// Named `expose_` on purpose: it should be visibly unusual at the call
    /// site. The only legitimate callers are the keystore encryptor and an
    /// explicit user-initiated export.
    pub fn expose_seed(&self) -> Zeroizing<[u8; 32]> {
        Zeroizing::new(*self.seed)
    }

    /// The internal `SigningKey`, rebuilt on demand.
    ///
    /// Rebuilding costs one SHA-512 and one scalar multiplication. That is
    /// wasteful for a validator signing thousands of times a second, and
    /// irrelevant for a wallet. We keep only the seed resident so there is
    /// exactly one copy of the secret in memory to reason about; the PoS
    /// milestone can add a cached-expansion variant behind the same API.
    pub(crate) fn signing_key(&self) -> SigningKey {
        SigningKey::from_bytes(&self.seed)
    }

    pub fn public_key(&self) -> &PublicKey {
        &self.public
    }

    /// The Zavion address controlled by this key.
    pub fn address(&self) -> Address {
        self.public.address()
    }
}

impl fmt::Debug for SecretKey {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        // Never, under any circumstances, print the seed.
        f.debug_struct("SecretKey")
            .field("seed", &"<redacted>")
            .field("address", &self.address().to_bech32("zon"))
            .finish()
    }
}

/// An Ed25519 public key (a compressed Edwards curve point).
#[derive(Clone, Copy, PartialEq, Eq)]
pub struct PublicKey(VerifyingKey);

impl PublicKey {
    pub const LEN: usize = 32;

    /// Parse a 32-byte compressed point.
    ///
    /// This *does* validate that the bytes decompress to a real curve point.
    /// Skipping that check is a classic invalid-curve attack vector.
    pub fn from_bytes(bytes: &[u8; 32]) -> Result<Self> {
        VerifyingKey::from_bytes(bytes)
            .map(PublicKey)
            .map_err(|_| Error::InvalidPublicKey)
    }

    pub fn from_slice(bytes: &[u8]) -> Result<Self> {
        if bytes.len() != Self::LEN {
            return Err(Error::InvalidKeyLength {
                expected: Self::LEN,
                got: bytes.len(),
            });
        }
        let mut a = [0u8; 32];
        a.copy_from_slice(bytes);
        Self::from_bytes(&a)
    }

    pub fn to_bytes(&self) -> [u8; 32] {
        self.0.to_bytes()
    }

    pub(crate) fn inner(&self) -> &VerifyingKey {
        &self.0
    }

    /// Derive the address this key controls.
    ///
    /// The tag makes this hash unusable in any other context: a value that is a
    /// valid address payload can never also be a valid txid or merkle node.
    pub fn address(&self) -> Address {
        let payload = tags::address().hash(&self.to_bytes());
        Address::from_pubkey_hash(payload.to_bytes())
    }

    pub fn to_hex(&self) -> String {
        hex::encode(self.to_bytes())
    }

    pub fn from_hex(s: &str) -> Result<Self> {
        let s = s.strip_prefix("0x").unwrap_or(s);
        let bytes = hex::decode(s).map_err(|e| Error::InvalidHex(e.to_string()))?;
        Self::from_slice(&bytes)
    }
}

impl fmt::Debug for PublicKey {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "PublicKey({})", self.to_hex())
    }
}

impl fmt::Display for PublicKey {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str(&self.to_hex())
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use zavion_primitives::HRP_MAINNET;

    #[test]
    fn generated_keys_are_distinct() {
        let a = SecretKey::generate();
        let b = SecretKey::generate();
        assert_ne!(a.public_key(), b.public_key());
        assert_ne!(a.address(), b.address());
    }

    #[test]
    fn key_derivation_is_deterministic_from_the_seed() {
        let seed = [0x42u8; 32];
        let a = SecretKey::from_seed(seed);
        let b = SecretKey::from_seed(seed);
        assert_eq!(a.public_key(), b.public_key());
        assert_eq!(a.address(), b.address());
        assert_eq!(*a.expose_seed(), *b.expose_seed());
    }

    #[test]
    fn rfc8032_test_vector_1() {
        // RFC 8032, section 7.1, TEST 1 — anchors our key expansion against the
        // published standard rather than against ourselves.
        let seed = hex::decode("9d61b19deffd5a60ba844af492ec2cc44449c5697b326919703bac031cae7f60")
            .unwrap();
        let sk = SecretKey::from_slice(&seed).unwrap();
        assert_eq!(
            sk.public_key().to_hex(),
            "d75a980182b10ab7d54bfed3c964073a0ee172f3daa62325af021a68f707511a"
        );
    }

    #[test]
    fn rfc8032_test_vector_3() {
        let seed = hex::decode("c5aa8df43f9f837bedb7442f31dcb7b166d38535076f094b85ce3a2e0b4458f7")
            .unwrap();
        let sk = SecretKey::from_slice(&seed).unwrap();
        assert_eq!(
            sk.public_key().to_hex(),
            "fc51cd8e6218a1a38da47ed00230f0580816ed13ba3303ac5deb911548908025"
        );
    }

    #[test]
    fn public_key_roundtrips_through_bytes_and_hex() {
        let sk = SecretKey::generate();
        let pk = *sk.public_key();
        assert_eq!(PublicKey::from_bytes(&pk.to_bytes()).unwrap(), pk);
        assert_eq!(PublicKey::from_hex(&pk.to_hex()).unwrap(), pk);
        assert_eq!(
            PublicKey::from_hex(&format!("0x{}", pk.to_hex())).unwrap(),
            pk
        );
    }

    #[test]
    fn invalid_public_keys_are_rejected() {
        assert!(PublicKey::from_slice(&[0u8; 31]).is_err());
        assert!(PublicKey::from_slice(&[0u8; 33]).is_err());
    }

    #[test]
    fn non_curve_points_are_rejected() {
        // A compressed Edwards point stores y plus a sign bit; decompression
        // recovers x by solving x^2 = (y^2 - 1)/(d*y^2 + 1). That only has a
        // solution when the right-hand side is a quadratic residue, which is
        // true for roughly half of all field elements. So about half of all
        // 32-byte strings are NOT valid public keys, and accepting them would
        // be a textbook invalid-curve attack.
        //
        // We assert the statistical property rather than hardcoding one "bad"
        // constant — picking such a constant by eye is exactly how you end up
        // asserting something that is not true. (Note that a byte string with
        // a non-canonical y >= p is *not* a good example: curve25519-dalek
        // reduces mod p, so it decompresses fine.)
        let mut rejected = 0;
        let mut accepted = 0;
        for i in 0u32..512 {
            let mut b = [0u8; 32];
            b[..4].copy_from_slice(&i.to_le_bytes());
            if PublicKey::from_bytes(&b).is_err() {
                rejected += 1;
            } else {
                accepted += 1;
            }
        }
        assert!(
            rejected > 100,
            "validation is not happening: only {rejected}/512 rejected"
        );
        assert!(accepted > 100, "sanity: some encodings must be valid");
    }

    #[test]
    fn address_is_stable_and_tagged() {
        let sk = SecretKey::from_seed([7u8; 32]);
        let addr = sk.address();
        // Version 0 = pay to Ed25519 public key hash.
        assert_eq!(addr.version(), 0);
        // The payload must be the TAGGED hash, not a bare SHA-256 of the key.
        let bare = crate::hash::sha256(&sk.public_key().to_bytes());
        assert_ne!(addr.payload(), bare.as_bytes());
        assert_eq!(
            addr.payload(),
            tags::address().hash(&sk.public_key().to_bytes()).as_bytes()
        );
        // And it round-trips as a string.
        let s = addr.to_bech32(HRP_MAINNET);
        assert_eq!(Address::from_bech32(&s, HRP_MAINNET).unwrap(), addr);
    }

    #[test]
    fn debug_never_leaks_the_secret() {
        let sk = SecretKey::from_seed([0xABu8; 32]);
        let printed = format!("{sk:?}");
        assert!(printed.contains("redacted"));
        assert!(
            !printed.contains("abab"),
            "secret material appeared in Debug output: {printed}"
        );
    }

    #[test]
    fn seed_length_is_validated() {
        assert!(SecretKey::from_slice(&[0u8; 31]).is_err());
        assert!(SecretKey::from_slice(&[0u8; 33]).is_err());
        assert!(SecretKey::from_slice(&[0u8; 32]).is_ok());
    }

    #[test]
    fn distinct_keys_give_distinct_addresses() {
        use std::collections::HashSet;
        let mut set = HashSet::new();
        for i in 0..256u16 {
            let sk = SecretKey::from_seed([(i & 0xff) as u8; 32]);
            set.insert(sk.address());
        }
        assert_eq!(set.len(), 256, "address derivation collided");
    }
}
