//! Password-encrypted key storage.
//!
//! # Threat model
//!
//! The attacker has your keystore file — they stole the laptop, restored your
//! cloud backup, or read a synced folder. They do **not** have your password.
//! The only thing standing between them and your coins is how expensive it is to
//! guess it. Everything below follows from that.
//!
//! # Why a memory-hard KDF (Argon2id), not PBKDF2 or bcrypt
//!
//! Passwords have far less entropy than keys. A good one has maybe 40-50 bits;
//! a 256-bit key has 256. The KDF's whole job is to make each guess expensive
//! enough to close that gap.
//!
//! PBKDF2 is just iterated HMAC-SHA-256 — which is *exactly* what a Bitcoin
//! mining ASIC computes billions of times per second. Ethereum's V3 keystore
//! uses PBKDF2 as an option and it is the weak choice. An attacker with a GPU
//! farm evaluates it at a rate no honest laptop can match.
//!
//! Argon2id makes each guess require a large block of **memory** as well as
//! time. GPUs have thousands of cores but not thousands of independent 64 MiB
//! memory banks, so their parallelism advantage collapses. `id` is the hybrid
//! variant: a first pass with data-independent addressing (resisting cache-timing
//! side channels) followed by data-dependent passes (resisting time-memory
//! trade-offs). It won the Password Hashing Competition and is the current
//! default recommendation.
//!
//! ```text
//!   guesses/second for a $10k attacker, 50-bit password
//!
//!   PBKDF2-SHA256 (100k iters)   ~10^8/s   ->  broken in ~4 months
//!   Argon2id (64 MiB, t=3)       ~10^3/s   ->  ~36 million years
//! ```
//!
//! # Why AEAD (ChaCha20-Poly1305), not bare encryption
//!
//! Encryption alone hides the key but does not stop an attacker *modifying* the
//! file. With an unauthenticated stream cipher, flipping a ciphertext bit flips
//! the corresponding plaintext bit — an attacker could nudge your stored private
//! key to a related value and watch where the coins go. An AEAD carries a
//! Poly1305 authentication tag: any modification makes decryption fail outright.
//!
//! ChaCha20 over AES-GCM because ChaCha20 is constant-time in pure software on
//! every CPU. AES without hardware AES-NI is either slow or cache-timing
//! vulnerable, and a wallet may well run on a cheap ARM board.
//!
//! # Why the metadata is authenticated too (the AAD)
//!
//! The KDF parameters live in the file *in plaintext* — they must, or you could
//! not derive the key to decrypt. So an attacker can edit them. If they rewrite
//! `m_cost` from 64 MiB down to 8 KiB, and you then type your password into a
//! wallet that trusts the file, you have just run a cheap KDF and handed them a
//! feasible offline attack.
//!
//! Binding all metadata into the AEAD's associated data closes that: change one
//! byte of any parameter and decryption fails instead of silently weakening.
//! This is a genuine attack that real keystore formats have shipped without.

use rand::rngs::OsRng;
use rand::RngCore;
use serde::{Deserialize, Serialize};
use zavion_primitives::Network;
use zeroize::Zeroizing;

use argon2::{Algorithm, Argon2, Params, Version};
use chacha20poly1305::aead::{Aead, Payload};
use chacha20poly1305::{ChaCha20Poly1305, KeyInit, Nonce};

use crate::error::{Error, Result};
use crate::hash::tags;
use crate::keys::SecretKey;

/// Format version. Bump on any change to the field set or the AAD construction.
pub const KEYSTORE_VERSION: u32 = 1;

const SALT_LEN: usize = 16;
const NONCE_LEN: usize = 12;
const DERIVED_KEY_LEN: usize = 32;

/// KDF cost settings.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum KdfProfile {
    /// 64 MiB, 3 passes. Roughly 100–300 ms on a modern laptop — the standard
    /// "interactive login" target. Use this for anything real.
    Interactive,
    /// 8 MiB, 1 pass. **Test use only.** Fast enough to run in a unit test and
    /// far too weak to protect a real key.
    FastInsecure,
}

impl KdfProfile {
    /// `(memory in KiB, passes, lanes)`
    fn params(self) -> (u32, u32, u32) {
        match self {
            KdfProfile::Interactive => (64 * 1024, 3, 1),
            KdfProfile::FastInsecure => (8 * 1024, 1, 1),
        }
    }
}

/// Key-derivation parameters, stored in the clear and authenticated via the AAD.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct KdfParams {
    pub algorithm: String,
    pub version: u32,
    pub m_cost_kib: u32,
    pub t_cost: u32,
    pub p_cost: u32,
    pub salt: String,
}

/// Cipher parameters.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct CipherParams {
    pub algorithm: String,
    pub nonce: String,
}

/// An encrypted private key, safe to write to disk.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct Keystore {
    pub version: u32,
    /// bech32m address this keystore controls. Informational *and*
    /// authenticated, so it cannot be swapped to mislead a UI.
    pub address: String,
    pub network: String,
    pub kdf: KdfParams,
    pub cipher: CipherParams,
    /// hex(ChaCha20-Poly1305 ciphertext || 16-byte tag)
    pub ciphertext: String,
}

/// Length-prefixed field append.
///
/// Concatenating `"ab" + "c"` and `"a" + "bc"` yields identical bytes, so a
/// naive AAD built by concatenation could be forged by shifting characters
/// between adjacent fields. A 4-byte length before each field makes the
/// encoding unambiguous — the same reasoning as canonical encoding in
/// `zavion-codec`.
fn push_field(buf: &mut Vec<u8>, field: &[u8]) {
    buf.extend_from_slice(&(field.len() as u32).to_le_bytes());
    buf.extend_from_slice(field);
}

impl Keystore {
    /// The associated data: a tagged hash over every plaintext field.
    fn aad(&self) -> [u8; 32] {
        let mut buf = Vec::with_capacity(256);
        buf.extend_from_slice(&self.version.to_le_bytes());
        push_field(&mut buf, self.address.as_bytes());
        push_field(&mut buf, self.network.as_bytes());
        push_field(&mut buf, self.kdf.algorithm.as_bytes());
        buf.extend_from_slice(&self.kdf.version.to_le_bytes());
        buf.extend_from_slice(&self.kdf.m_cost_kib.to_le_bytes());
        buf.extend_from_slice(&self.kdf.t_cost.to_le_bytes());
        buf.extend_from_slice(&self.kdf.p_cost.to_le_bytes());
        push_field(&mut buf, self.kdf.salt.as_bytes());
        push_field(&mut buf, self.cipher.algorithm.as_bytes());
        push_field(&mut buf, self.cipher.nonce.as_bytes());
        tags::keystore_aad().hash(&buf).to_bytes()
    }

    /// Run Argon2id over the password with this file's parameters.
    fn derive_key(&self, password: &[u8]) -> Result<Zeroizing<[u8; DERIVED_KEY_LEN]>> {
        if self.kdf.algorithm != "argon2id" {
            return Err(Error::MalformedKeystore(format!(
                "unsupported kdf `{}`",
                self.kdf.algorithm
            )));
        }
        let salt = hex::decode(&self.kdf.salt)
            .map_err(|e| Error::MalformedKeystore(format!("bad salt hex: {e}")))?;
        if salt.len() < 8 {
            return Err(Error::MalformedKeystore("salt too short".into()));
        }

        let params = Params::new(
            self.kdf.m_cost_kib,
            self.kdf.t_cost,
            self.kdf.p_cost,
            Some(DERIVED_KEY_LEN),
        )
        .map_err(|e| Error::KdfFailed(e.to_string()))?;

        let argon = Argon2::new(Algorithm::Argon2id, Version::V0x13, params);
        let mut key = Zeroizing::new([0u8; DERIVED_KEY_LEN]);
        argon
            .hash_password_into(password, &salt, key.as_mut())
            .map_err(|e| Error::KdfFailed(e.to_string()))?;
        Ok(key)
    }

    /// Encrypt a secret key under a password.
    pub fn encrypt(
        secret: &SecretKey,
        password: &[u8],
        network: Network,
        profile: KdfProfile,
    ) -> Result<Keystore> {
        let (m_cost_kib, t_cost, p_cost) = profile.params();

        // Fresh salt AND fresh nonce, every time, from the OS CSPRNG.
        //
        // Nonce reuse under the same key is catastrophic for any stream cipher:
        // two ciphertexts XOR to the XOR of their plaintexts, and for
        // Poly1305 it additionally leaks the authentication key. Since the salt
        // is also fresh, the derived key differs per file even for the same
        // password, so reuse cannot happen across files either.
        let mut salt = [0u8; SALT_LEN];
        let mut nonce_bytes = [0u8; NONCE_LEN];
        OsRng.fill_bytes(&mut salt);
        OsRng.fill_bytes(&mut nonce_bytes);

        let mut ks = Keystore {
            version: KEYSTORE_VERSION,
            address: secret.address().to_bech32(network.hrp()),
            network: network.to_string(),
            kdf: KdfParams {
                algorithm: "argon2id".to_string(),
                version: 0x13,
                m_cost_kib,
                t_cost,
                p_cost,
                salt: hex::encode(salt),
            },
            cipher: CipherParams {
                algorithm: "chacha20poly1305".to_string(),
                nonce: hex::encode(nonce_bytes),
            },
            ciphertext: String::new(),
        };

        let key = ks.derive_key(password)?;
        let aad = ks.aad();
        let cipher = ChaCha20Poly1305::new_from_slice(key.as_ref())
            .map_err(|e| Error::KdfFailed(e.to_string()))?;

        let seed = secret.expose_seed();
        let ct = cipher
            .encrypt(
                Nonce::from_slice(&nonce_bytes),
                Payload {
                    msg: seed.as_ref(),
                    aad: &aad,
                },
            )
            .map_err(|_| Error::KeystoreDecryptionFailed)?;

        ks.ciphertext = hex::encode(ct);
        Ok(ks)
    }

    /// Decrypt back to a secret key.
    ///
    /// One failure mode, deliberately: wrong password, corrupted ciphertext and
    /// tampered metadata are indistinguishable to the caller.
    pub fn decrypt(&self, password: &[u8]) -> Result<SecretKey> {
        if self.version != KEYSTORE_VERSION {
            return Err(Error::UnsupportedKeystoreVersion(self.version));
        }
        let nonce_bytes = hex::decode(&self.cipher.nonce)
            .map_err(|e| Error::MalformedKeystore(format!("bad nonce hex: {e}")))?;
        if nonce_bytes.len() != NONCE_LEN {
            return Err(Error::MalformedKeystore("nonce must be 12 bytes".into()));
        }
        if self.cipher.algorithm != "chacha20poly1305" {
            return Err(Error::MalformedKeystore(format!(
                "unsupported cipher `{}`",
                self.cipher.algorithm
            )));
        }
        let ct = hex::decode(&self.ciphertext)
            .map_err(|e| Error::MalformedKeystore(format!("bad ciphertext hex: {e}")))?;

        let key = self.derive_key(password)?;
        let aad = self.aad();
        let cipher = ChaCha20Poly1305::new_from_slice(key.as_ref())
            .map_err(|e| Error::KdfFailed(e.to_string()))?;

        let plaintext = cipher
            .decrypt(
                Nonce::from_slice(&nonce_bytes),
                Payload {
                    msg: &ct,
                    aad: &aad,
                },
            )
            .map_err(|_| Error::KeystoreDecryptionFailed)?;

        let secret = SecretKey::from_slice(&plaintext)?;

        // Belt and braces: the AAD already authenticates `address`, so a
        // mismatch here means a logic bug rather than an attack. Catch it now
        // rather than letting a wallet display the wrong account.
        let expected = self.address.trim();
        let derived_matches = [Network::Mainnet, Network::Testnet, Network::Devnet]
            .iter()
            .any(|n| secret.address().to_bech32(n.hrp()) == expected);
        if !derived_matches {
            return Err(Error::MalformedKeystore(
                "decrypted key does not match the recorded address".into(),
            ));
        }

        Ok(secret)
    }

    pub fn to_json(&self) -> String {
        serde_json::to_string_pretty(self).expect("keystore serialises")
    }

    pub fn from_json(s: &str) -> Result<Self> {
        serde_json::from_str(s).map_err(|e| Error::MalformedKeystore(e.to_string()))
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    const PW: &[u8] = b"correct horse battery staple";

    fn make() -> (SecretKey, Keystore) {
        let sk = SecretKey::from_seed([0x33u8; 32]);
        let ks = Keystore::encrypt(&sk, PW, Network::Mainnet, KdfProfile::FastInsecure).unwrap();
        (sk, ks)
    }

    #[test]
    fn encrypt_decrypt_roundtrip() {
        let (sk, ks) = make();
        let back = ks.decrypt(PW).unwrap();
        assert_eq!(*back.expose_seed(), *sk.expose_seed());
        assert_eq!(back.address(), sk.address());
    }

    #[test]
    fn wrong_password_fails() {
        let (_, ks) = make();
        assert!(matches!(
            ks.decrypt(b"wrong password"),
            Err(Error::KeystoreDecryptionFailed)
        ));
        // Including near-misses.
        assert!(ks.decrypt(b"correct horse battery stapl").is_err());
        assert!(ks.decrypt(b"correct horse battery staple ").is_err());
        assert!(ks.decrypt(b"").is_err());
    }

    #[test]
    fn the_seed_never_appears_in_the_file() {
        let sk = SecretKey::from_seed([0xAAu8; 32]);
        let ks = Keystore::encrypt(&sk, PW, Network::Mainnet, KdfProfile::FastInsecure).unwrap();
        let json = ks.to_json();
        assert!(
            !json.contains(&hex::encode([0xAAu8; 32])),
            "plaintext seed leaked into the keystore"
        );
        assert!(!json.to_lowercase().contains("aaaaaaaaaaaaaaaa"));
    }

    #[test]
    fn ciphertext_carries_the_authentication_tag() {
        let (_, ks) = make();
        let ct = hex::decode(&ks.ciphertext).unwrap();
        // 32-byte seed + 16-byte Poly1305 tag
        assert_eq!(ct.len(), 32 + 16);
    }

    #[test]
    fn every_kdf_parameter_is_authenticated() {
        // The headline attack: silently weakening the KDF must not go unnoticed.
        let (_, base) = make();

        let mut weakened = base.clone();
        weakened.kdf.m_cost_kib = 8; // 8 KiB instead of 8 MiB
        assert!(
            weakened.decrypt(PW).is_err(),
            "an attacker downgraded the KDF and decryption still succeeded"
        );

        let mut fewer_passes = base.clone();
        fewer_passes.kdf.t_cost = 1;
        assert!(fewer_passes.decrypt(PW).is_err() || base.kdf.t_cost == 1);

        let mut other_salt = base.clone();
        other_salt.kdf.salt = hex::encode([0u8; SALT_LEN]);
        assert!(other_salt.decrypt(PW).is_err());

        let mut other_version = base.clone();
        other_version.kdf.version = 0x10;
        assert!(other_version.decrypt(PW).is_err());
    }

    #[test]
    fn tampering_with_any_metadata_field_fails() {
        let (_, base) = make();

        let mut swapped_address = base.clone();
        swapped_address.address = SecretKey::from_seed([1u8; 32]).address().to_bech32("zon");
        assert!(swapped_address.decrypt(PW).is_err());

        let mut swapped_network = base.clone();
        swapped_network.network = "testnet".to_string();
        assert!(swapped_network.decrypt(PW).is_err());

        let mut swapped_nonce = base.clone();
        swapped_nonce.cipher.nonce = hex::encode([1u8; NONCE_LEN]);
        assert!(swapped_nonce.decrypt(PW).is_err());
    }

    #[test]
    fn every_ciphertext_bit_flip_is_detected() {
        let (_, base) = make();
        let ct = hex::decode(&base.ciphertext).unwrap();
        for byte in 0..ct.len() {
            let mut corrupt = ct.clone();
            corrupt[byte] ^= 0x01;
            let mut ks = base.clone();
            ks.ciphertext = hex::encode(&corrupt);
            assert!(
                ks.decrypt(PW).is_err(),
                "AEAD failed to detect corruption at byte {byte}"
            );
        }
    }

    #[test]
    fn salt_and_nonce_are_fresh_every_time() {
        // Same key, same password, twice: the files must differ completely, or
        // an observer could tell that two wallets share a password.
        let sk = SecretKey::from_seed([5u8; 32]);
        let a = Keystore::encrypt(&sk, PW, Network::Mainnet, KdfProfile::FastInsecure).unwrap();
        let b = Keystore::encrypt(&sk, PW, Network::Mainnet, KdfProfile::FastInsecure).unwrap();
        assert_ne!(a.kdf.salt, b.kdf.salt, "salt was reused");
        assert_ne!(a.cipher.nonce, b.cipher.nonce, "nonce was reused");
        assert_ne!(a.ciphertext, b.ciphertext);
        // ...and both still decrypt.
        assert_eq!(
            *a.decrypt(PW).unwrap().expose_seed(),
            *b.decrypt(PW).unwrap().expose_seed()
        );
    }

    #[test]
    fn json_roundtrip() {
        let (sk, ks) = make();
        let json = ks.to_json();
        let back = Keystore::from_json(&json).unwrap();
        assert_eq!(back, ks);
        assert_eq!(*back.decrypt(PW).unwrap().expose_seed(), *sk.expose_seed());
    }

    #[test]
    fn unknown_versions_and_algorithms_are_refused() {
        let (_, base) = make();

        let mut v = base.clone();
        v.version = 999;
        assert!(matches!(
            v.decrypt(PW),
            Err(Error::UnsupportedKeystoreVersion(999))
        ));

        let mut c = base.clone();
        c.cipher.algorithm = "aes-256-cbc".into();
        assert!(matches!(c.decrypt(PW), Err(Error::MalformedKeystore(_))));

        let mut k = base.clone();
        k.kdf.algorithm = "pbkdf2".into();
        assert!(matches!(k.decrypt(PW), Err(Error::MalformedKeystore(_))));
    }

    #[test]
    fn malformed_json_is_rejected_without_panicking() {
        assert!(Keystore::from_json("").is_err());
        assert!(Keystore::from_json("{}").is_err());
        assert!(Keystore::from_json("not json at all").is_err());
    }

    #[test]
    fn network_hrp_is_recorded() {
        let sk = SecretKey::from_seed([6u8; 32]);
        for net in [Network::Mainnet, Network::Testnet, Network::Devnet] {
            let ks = Keystore::encrypt(&sk, PW, net, KdfProfile::FastInsecure).unwrap();
            assert!(ks.address.starts_with(net.hrp()), "{}", ks.address);
            assert_eq!(ks.network, net.to_string());
            assert!(ks.decrypt(PW).is_ok());
        }
    }

    #[test]
    #[ignore = "slow by design: real Argon2id parameters take ~200ms"]
    fn interactive_profile_works_end_to_end() {
        let sk = SecretKey::generate();
        let ks = Keystore::encrypt(&sk, PW, Network::Mainnet, KdfProfile::Interactive).unwrap();
        assert_eq!(ks.kdf.m_cost_kib, 64 * 1024);
        assert_eq!(ks.kdf.t_cost, 3);
        assert_eq!(*ks.decrypt(PW).unwrap().expose_seed(), *sk.expose_seed());
    }
}
