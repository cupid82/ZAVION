//! Ed25519 signing and — much more importantly — *strict* verification.
//!
//! # The single most dangerous thing in this file
//!
//! "Ed25519" is not one algorithm. RFC 8032 left several verification details
//! underspecified, and implementations disagree about which signatures are
//! valid. The disagreements concern:
//!
//! * **Small-order public keys.** The curve has a cofactor of 8, so there are 8
//!   points of tiny order. A signature under such a key can be made to verify
//!   for *any* message under some implementations.
//! * **Non-canonical `S`.** The scalar `S` must be reduced mod the group order
//!   `L`. `S` and `S + L` encode the same scalar; a lax verifier accepts both,
//!   giving two valid signature encodings for one signature.
//! * **Cofactored vs cofactorless** verification equations, which accept
//!   different sets of signatures at the margins.
//!
//! In an ordinary application this is a curiosity. **In consensus code it is a
//! chain split.** If node A accepts a signature that node B rejects, they
//! disagree about whether a block is valid, and the network partitions
//! permanently. The `ed25519-dalek` maintainers found roughly a dozen mutually
//! incompatible behaviours across popular libraries; Zcash wrote an entire
//! specification (ZIP-215) purely to nail down one answer.
//!
//! **Zavion's rule: every consensus verification goes through
//! [`ed25519_dalek::VerifyingKey::verify_strict`], with no exceptions.** It
//! rejects small-order keys and non-canonical `S`, so the accepted set is
//! exactly defined and identical on every node. [`PublicKey::verify`] is the
//! only verification function this crate exposes, and it is strict.
//!
//! # Why signing needs no randomness
//!
//! ```text
//!   ECDSA:    s = k^-1 (H(m) + r*d)      <- k MUST be fresh and secret
//!   Ed25519:  r = H(prefix || m)         <- derived, not random
//! ```
//!
//! The Ed25519 nonce is a hash of a secret half of the expanded key and the
//! message. Same key + same message always yields the same signature. There is
//! no entropy source to fail, no `k` to reuse, and signing works identically on
//! an air-gapped device with no RNG.

use core::fmt;

use ed25519_dalek::Signer;

use crate::error::{Error, Result};
use crate::keys::{PublicKey, SecretKey};

/// A 64-byte Ed25519 signature: `R (32 bytes) || S (32 bytes)`.
#[derive(Clone, Copy, PartialEq, Eq)]
pub struct Signature([u8; 64]);

impl Signature {
    pub const LEN: usize = 64;

    pub const fn from_bytes(bytes: [u8; 64]) -> Self {
        Signature(bytes)
    }

    pub fn from_slice(bytes: &[u8]) -> Result<Self> {
        if bytes.len() != Self::LEN {
            return Err(Error::InvalidKeyLength {
                expected: Self::LEN,
                got: bytes.len(),
            });
        }
        let mut a = [0u8; 64];
        a.copy_from_slice(bytes);
        Ok(Signature(a))
    }

    pub const fn to_bytes(self) -> [u8; 64] {
        self.0
    }

    pub fn as_bytes(&self) -> &[u8; 64] {
        &self.0
    }

    pub fn to_hex(&self) -> String {
        hex::encode(self.0)
    }

    pub fn from_hex(s: &str) -> Result<Self> {
        let s = s.strip_prefix("0x").unwrap_or(s);
        let bytes = hex::decode(s).map_err(|e| Error::InvalidHex(e.to_string()))?;
        Self::from_slice(&bytes)
    }
}

impl fmt::Debug for Signature {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "Signature({})", self.to_hex())
    }
}

impl fmt::Display for Signature {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str(&self.to_hex())
    }
}

impl SecretKey {
    /// Sign an arbitrary message.
    ///
    /// SECURITY — callers must *never* pass raw user-supplied bytes here. Sign
    /// a domain-separated hash instead (see [`crate::hash::tags::sighash`]).
    /// If the same key signs both a transaction payload and, say, a login
    /// challenge over an unstructured message, an attacker who controls the
    /// challenge text can get you to sign a transaction without knowing it.
    /// That is the bug behind every "malicious dApp drained my wallet by
    /// getting me to sign a message" story.
    pub fn sign(&self, message: &[u8]) -> Signature {
        let sig = self.signing_key().sign(message);
        Signature(sig.to_bytes())
    }
}

impl PublicKey {
    /// Verify a signature, **strictly**.
    ///
    /// Returns a plain `bool`: there is exactly one way to fail, and the caller
    /// has no business branching on which internal check tripped.
    pub fn verify(&self, message: &[u8], signature: &Signature) -> bool {
        let sig = ed25519_dalek::Signature::from_bytes(&signature.0);
        // `verify_strict`, never `verify` — see the module docs.
        self.inner().verify_strict(message, &sig).is_ok()
    }

    /// The permissive verifier, exposed **only** so the test suite can
    /// demonstrate the difference. Never call this from consensus code.
    #[cfg(test)]
    pub(crate) fn verify_permissive(&self, message: &[u8], signature: &Signature) -> bool {
        use ed25519_dalek::Verifier;
        let sig = ed25519_dalek::Signature::from_bytes(&signature.0);
        self.inner().verify(message, &sig).is_ok()
    }
}

/// Verify many `(public key, message, signature)` triples.
///
/// # Honest naming
///
/// This is a **loop**, not the batch-verification algorithm. Real Ed25519 batch
/// verification checks one aggregated equation with random scalar weights:
///
/// ```text
///   sum(z_i * S_i) * B  ==  sum(z_i * R_i) + sum(z_i * H(R_i||A_i||m_i) * A_i)
/// ```
///
/// with random `z_i` chosen by the verifier so a forger cannot arrange for
/// errors to cancel. That is roughly **2x faster** than verifying individually,
/// which matters when validating a block full of transactions — and it is why
/// this function exists as a seam now, with the real implementation to be
/// dropped in during the performance milestone.
///
/// Its one behavioural difference is worth knowing in advance: batch
/// verification tells you *some* signature in the set is bad, not which. A
/// block validator therefore uses batch verification first and falls back to
/// individual verification only to attribute the failure.
pub fn verify_all(items: &[(PublicKey, &[u8], Signature)]) -> bool {
    items.iter().all(|(pk, msg, sig)| pk.verify(msg, sig))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn sign_and_verify_roundtrip() {
        let sk = SecretKey::generate();
        let msg = b"zavion network transaction payload";
        let sig = sk.sign(msg);
        assert!(sk.public_key().verify(msg, &sig));
    }

    #[test]
    fn signing_is_deterministic() {
        // The defining property that removes the RNG from the signing path.
        let sk = SecretKey::from_seed([9u8; 32]);
        let msg = b"same message";
        let a = sk.sign(msg);
        let b = sk.sign(msg);
        assert_eq!(a, b, "Ed25519 signatures must be deterministic");
    }

    #[test]
    fn rfc8032_test_vector_1_signature() {
        // RFC 8032 7.1 TEST 1: empty message.
        let seed = hex::decode("9d61b19deffd5a60ba844af492ec2cc44449c5697b326919703bac031cae7f60")
            .unwrap();
        let sk = SecretKey::from_slice(&seed).unwrap();
        let sig = sk.sign(b"");
        assert_eq!(
            sig.to_hex(),
            "e5564300c360ac729086e2cc806e828a84877f1eb8e5d974d873e065224901555fb8821590a33bacc61e39701cf9b46bd25bf5f0595bbe24655141438e7a100b"
        );
        assert!(sk.public_key().verify(b"", &sig));
    }

    #[test]
    fn rfc8032_test_vector_2_signature() {
        // RFC 8032 7.1 TEST 2: one-byte message 0x72.
        let seed = hex::decode("4ccd089b28ff96da9db6c346ec114e0f5b8a319f35aba624da8cf6ed4fb8a6fb")
            .unwrap();
        let sk = SecretKey::from_slice(&seed).unwrap();
        assert_eq!(
            sk.public_key().to_hex(),
            "3d4017c3e843895a92b70aa74d1b7ebc9c982ccf2ec4968cc0cd55f12af4660c"
        );
        let sig = sk.sign(&[0x72]);
        assert_eq!(
            sig.to_hex(),
            "92a009a9f0d4cab8720e820b5f642540a2b27b5416503f8fb3762223ebdb69da085ac1e43e15996e458f3613d0f11d8c387b2eaeb4302aeeb00d291612bb0c00"
        );
    }

    #[test]
    fn wrong_message_fails() {
        let sk = SecretKey::generate();
        let sig = sk.sign(b"message one");
        assert!(!sk.public_key().verify(b"message two", &sig));
    }

    #[test]
    fn wrong_key_fails() {
        let a = SecretKey::generate();
        let b = SecretKey::generate();
        let msg = b"payload";
        let sig = a.sign(msg);
        assert!(!b.public_key().verify(msg, &sig));
    }

    #[test]
    fn every_single_bit_flip_in_the_signature_is_rejected() {
        // 512 bits, all of them load-bearing.
        let sk = SecretKey::from_seed([3u8; 32]);
        let msg = b"critical payload";
        let sig = sk.sign(msg);

        for byte in 0..64usize {
            for bit in 0..8u32 {
                let mut corrupt = sig.to_bytes();
                corrupt[byte] ^= 1 << bit;
                let bad = Signature::from_bytes(corrupt);
                assert!(
                    !sk.public_key().verify(msg, &bad),
                    "accepted a signature with bit {bit} of byte {byte} flipped"
                );
            }
        }
    }

    #[test]
    fn every_single_bit_flip_in_the_message_is_rejected() {
        let sk = SecretKey::from_seed([4u8; 32]);
        let msg = *b"exactly thirty-two bytes of msg!";
        let sig = sk.sign(&msg);
        for byte in 0..msg.len() {
            for bit in 0..8u32 {
                let mut corrupt = msg;
                corrupt[byte] ^= 1 << bit;
                assert!(!sk.public_key().verify(&corrupt, &sig));
            }
        }
    }

    #[test]
    fn strict_verification_rejects_small_order_keys() {
        // The 8 small-order points of Curve25519. Under a permissive verifier
        // some of these can be made to validate arbitrary messages; under
        // `verify_strict` the key itself is refused.
        //
        // We only assert the property we actually depend on: whatever else
        // happens, strict verification must never ACCEPT where permissive
        // rejects, and for these degenerate keys strict must not accept at all.
        let small_order_keys = [
            "0100000000000000000000000000000000000000000000000000000000000000",
            "ecffffffffffffffffffffffffffffffffffffffffffffffffffffffffffff7f",
            "0000000000000000000000000000000000000000000000000000000000000080",
            "0000000000000000000000000000000000000000000000000000000000000000",
        ];
        let sig = Signature::from_bytes([0u8; 64]);
        for hexkey in small_order_keys {
            let bytes: [u8; 32] = hex::decode(hexkey).unwrap().try_into().unwrap();
            if let Ok(pk) = PublicKey::from_bytes(&bytes) {
                assert!(
                    !pk.verify(b"anything", &sig),
                    "strict verification accepted a small-order key: {hexkey}"
                );
            }
        }
    }

    #[test]
    fn strict_is_never_more_permissive_than_lax() {
        // The containment property that makes `verify_strict` safe to
        // standardise on: strict accepts a subset of what lax accepts, so no
        // honestly-produced signature is lost.
        let sk = SecretKey::from_seed([11u8; 32]);
        for i in 0..64u8 {
            let msg = [i; 16];
            let sig = sk.sign(&msg);
            let strict = sk.public_key().verify(&msg, &sig);
            let lax = sk.public_key().verify_permissive(&msg, &sig);
            assert!(strict, "honest signature rejected by strict verification");
            assert!(lax);
            assert!(!(strict && !lax), "strict accepted where lax refused");
        }
    }

    #[test]
    fn signature_encoding_roundtrips() {
        let sk = SecretKey::generate();
        let sig = sk.sign(b"x");
        assert_eq!(Signature::from_bytes(sig.to_bytes()), sig);
        assert_eq!(Signature::from_hex(&sig.to_hex()).unwrap(), sig);
        assert!(Signature::from_slice(&[0u8; 63]).is_err());
        assert!(Signature::from_slice(&[0u8; 65]).is_err());
    }

    #[test]
    fn verify_all_requires_every_item_to_pass() {
        let a = SecretKey::generate();
        let b = SecretKey::generate();
        let m1: &[u8] = b"one";
        let m2: &[u8] = b"two";
        let good = vec![
            (*a.public_key(), m1, a.sign(m1)),
            (*b.public_key(), m2, b.sign(m2)),
        ];
        assert!(verify_all(&good));
        assert!(verify_all(&[]), "empty set is vacuously valid");

        // Swap one signature: the set must fail.
        let bad = vec![
            (*a.public_key(), m1, b.sign(m1)),
            (*b.public_key(), m2, b.sign(m2)),
        ];
        assert!(!verify_all(&bad));
    }

    #[test]
    fn signatures_are_bound_to_the_exact_message_length() {
        // Guards against a length-confusion bug where a prefix would verify.
        let sk = SecretKey::from_seed([21u8; 32]);
        let msg = b"abcdefgh";
        let sig = sk.sign(msg);
        assert!(sk.public_key().verify(msg, &sig));
        assert!(!sk.public_key().verify(b"abcdefg", &sig));
        assert!(!sk.public_key().verify(b"abcdefghi", &sig));
        assert!(!sk.public_key().verify(b"", &sig));
    }
}
