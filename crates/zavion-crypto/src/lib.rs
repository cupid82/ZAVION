//! # zavion-crypto
//!
//! Every cryptographic operation the Zavion Network performs, and — more
//! importantly — a written record of *why* each choice was made.
//!
//! ## The choices, in one table
//!
//! | Concern | Choice | Chief reason |
//! |---|---|---|
//! | Hash | SHA-256 | Ubiquitous, hardware-accelerated, 128-bit collision resistance |
//! | Domain separation | BIP-340 tagged hashing | One hash function per purpose; blocks cross-protocol attacks |
//! | Proof-of-work | double SHA-256 | Length-extension safe; compatible with existing mining hardware |
//! | Merkle tree | RFC 6962 shape, tagged nodes | Avoids CVE-2012-2459 and second-preimage forgery |
//! | Signatures | Ed25519 | Deterministic nonces, non-malleable, fast |
//! | Verification | `verify_strict` only | One definition of "valid" on every node, or the chain splits |
//! | Key storage KDF | Argon2id | Memory-hard: destroys the GPU/ASIC advantage |
//! | Key storage cipher | ChaCha20-Poly1305 | Authenticated; constant-time in software everywhere |
//!
//! ## Module map
//!
//! * [`wordlist`] — the 2048 BIP-39 English words, embedded and digest-pinned.
//! * [`bip39`] — mnemonics: the 11-bit ⇄ byte packing, [`Mnemonic`], [`Seed`].
//! * [`sha256_ref`] — SHA-256 written from scratch. **Not used in production**;
//!   it exists to be understood, and to differentially test the real one.
//! * [`hash`] — the production hashing surface and the domain tag registry.
//! * [`merkle`] — trees and inclusion proofs.
//! * [`keys`] — Ed25519 key material, address derivation.
//! * [`signature`] — signing and strict verification.
//! * [`keystore`] — password-encrypted key files.
//!
//! ## The rule this crate exists to enforce
//!
//! > Do not invent cryptography. Do understand every primitive you deploy well
//! > enough to have implemented it once.
//!
//! Both halves matter. Deploying hand-rolled crypto is reckless. Deploying
//! crypto you cannot explain is *also* reckless, just less obviously so — you
//! will not notice when you use it wrong, and using it wrong is how essentially
//! every real-world break happens.

#![forbid(unsafe_code)]

pub mod bip39;
pub mod error;
pub mod hash;
pub mod keys;
pub mod keystore;
pub mod merkle;
pub mod sha256_ref;
pub mod signature;
pub mod wordlist;

pub use bip39::{pack_11_bits, unpack_11_bits, Mnemonic, Seed, WordCount};
pub use error::{Error, Result};
pub use hash::{sha256, sha256d, tags, Tag};
pub use keys::{PublicKey, SecretKey};
pub use keystore::{KdfProfile, Keystore};
pub use merkle::{merkle_proof, merkle_root, verify_proof, MerkleProof};
pub use signature::{verify_all, Signature};
pub use wordlist::{english, index_of, word};

#[cfg(test)]
mod integration_tests {
    use super::*;
    use zavion_primitives::{Address, Network, HRP_MAINNET};

    /// The full Milestone 1 pipeline, end to end:
    /// generate a key -> derive an address -> sign -> verify -> encrypt at rest
    /// -> restore -> prove a transaction's inclusion in a merkle tree.
    #[test]
    fn end_to_end_wallet_lifecycle() {
        // 1. Generate.
        let sk = SecretKey::generate();
        let addr = sk.address();
        let addr_str = addr.to_bech32(HRP_MAINNET);
        assert_eq!(addr_str.len(), 63);
        assert!(addr_str.starts_with("zon1"));

        // 2. The address round-trips through its string form.
        assert_eq!(Address::from_bech32(&addr_str, HRP_MAINNET).unwrap(), addr);

        // 3. Sign a domain-separated payload, never raw bytes.
        let payload = b"transfer 10 ZON to zon1...";
        let sighash = tags::sighash().hash(payload);
        let sig = sk.sign(sighash.as_bytes());
        assert!(sk.public_key().verify(sighash.as_bytes(), &sig));

        // 4. The same bytes under a different domain must NOT verify — this is
        //    what stops a signature over one object being replayed as another.
        let as_txid = tags::txid().hash(payload);
        assert_ne!(sighash, as_txid);
        assert!(!sk.public_key().verify(as_txid.as_bytes(), &sig));

        // 5. Encrypt at rest and restore.
        let ks = Keystore::encrypt(
            &sk,
            b"a strong password",
            Network::Mainnet,
            KdfProfile::FastInsecure,
        )
        .unwrap();
        let restored = ks.decrypt(b"a strong password").unwrap();
        assert_eq!(restored.address(), addr);
        // ...and the restored key produces byte-identical signatures.
        assert_eq!(restored.sign(sighash.as_bytes()), sig);

        // 6. Commit a set of transaction ids to a merkle root and prove one.
        let txids: Vec<_> = (0..7u8).map(|i| tags::txid().hash(&[i])).collect();
        let root = merkle_root(&txids);
        let proof = merkle_proof(&txids, 3).unwrap();
        assert!(verify_proof(&root, &txids[3], &proof));
        assert!(!verify_proof(&root, &txids[4], &proof));
    }

    #[test]
    fn two_independent_sha256_implementations_agree() {
        // The claim the whole `sha256_ref` module exists to support.
        for len in [0usize, 1, 55, 56, 63, 64, 65, 1000] {
            let msg = vec![0x5au8; len];
            assert_eq!(
                sha256_ref::sha256_reference(&msg),
                sha256(&msg).to_bytes(),
                "implementations diverge at length {len}"
            );
        }
    }

    #[test]
    fn signing_the_same_data_under_different_domains_gives_different_signatures() {
        let sk = SecretKey::from_seed([77u8; 32]);
        let data = b"ambiguous payload";
        let a = sk.sign(tags::txid().hash(data).as_bytes());
        let b = sk.sign(tags::sighash().hash(data).as_bytes());
        let c = sk.sign(tags::block_header().hash(data).as_bytes());
        assert_ne!(a, b);
        assert_ne!(b, c);
        assert_ne!(a, c);
    }
}
