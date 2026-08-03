//! Hashing, and the domain separation discipline that goes with it.
//!
//! # The problem domain separation solves
//!
//! A blockchain hashes many *different kinds* of thing with the same function:
//! transactions, block headers, merkle leaves, merkle branches, signature
//! payloads, addresses. If they all go through a bare `sha256(bytes)`, then a
//! byte string that is valid in two contexts has the **same hash in both**.
//!
//! That is not hypothetical. Bitcoin's merkle tree hashes leaves and internal
//! nodes identically, so a 64-byte "transaction" can be crafted whose bytes are
//! also a valid internal node. This lets an attacker present a fake merkle proof
//! to an SPV light client for a transaction that was never in the block. The
//! attack has a name — it is why every serious tree built since 2013 (RFC 6962
//! certificate transparency, Ethereum, BIP-340) prefixes leaves and branches
//! differently.
//!
//! # The fix: tagged hashing (BIP-340 style)
//!
//! ```text
//!   tagged(tag, m) = SHA256( SHA256(tag) || SHA256(tag) || m )
//! ```
//!
//! Three properties, all of which matter:
//!
//! 1. **Separation.** Different tags give unrelated hash functions. A leaf hash
//!    can never equal a branch hash, whatever the attacker supplies as `m`.
//! 2. **Free length-extension immunity.** `SHA256(tag)` is 32 bytes, so the
//!    prefix is exactly 64 bytes = one full compression block. An attacker who
//!    knows `tagged(tag, m)` still cannot extend it into `tagged(tag, m||x)`
//!    without knowing `m`, because the prefix is not something they control.
//! 3. **Cheap.** The 64-byte prefix is one extra compression call, and
//!    [`Tag`] precomputes it once so the per-call cost is a single `update`.
//!
//! # Which hash goes where
//!
//! | Use                       | Function                 | Why                            |
//! |---------------------------|--------------------------|--------------------------------|
//! | Proof-of-work block hash  | [`sha256d`]              | see below                      |
//! | Transaction id            | [`tags::TXID`]           | domain separated               |
//! | Signature payload         | [`tags::SIGHASH`]        | must never collide with a txid |
//! | Merkle leaf               | [`tags::MERKLE_LEAF`]    | blocks the attack above        |
//! | Merkle branch             | [`tags::MERKLE_BRANCH`]  | must differ from the leaf tag  |
//! | Address from a public key | [`tags::ADDRESS`]        | domain separated               |
//!
//! ## Why proof-of-work uses plain double-SHA-256 instead of a tagged hash
//!
//! A deliberate exception. The PoW hash is evaluated *quintillions* of times per
//! second by hardware that does nothing else, over a fixed-length header. There
//! is no cross-protocol confusion to protect against — an 80-byte header cannot
//! be mistaken for anything else — so the tag buys no security here, while
//! double-SHA-256 keeps us compatible with the enormous body of existing mining
//! tooling, and is itself length-extension immune. Every other hash in the
//! system is tagged.

use sha2::{Digest, Sha256};
use zavion_primitives::Hash256;

/// Plain SHA-256.
///
/// Prefer a [`Tag`] unless you have a specific reason not to. Bare hashing is
/// correct here only because callers in this crate know exactly what they are
/// doing with it.
pub fn sha256(data: &[u8]) -> Hash256 {
    let mut h = Sha256::new();
    h.update(data);
    finish(h)
}

/// SHA-256 applied twice: `SHA256(SHA256(m))`.
///
/// Satoshi's choice for Bitcoin. The usual justification is length-extension
/// immunity — the second pass hides the internal state that makes extension
/// possible. It is also, incidentally, what every SHA-256 ASIC on earth is
/// wired to compute.
pub fn sha256d(data: &[u8]) -> Hash256 {
    let mut h = Sha256::new();
    h.update(data);
    let first = h.finalize();
    let mut h2 = Sha256::new();
    h2.update(first);
    finish(h2)
}

fn finish(h: Sha256) -> Hash256 {
    let out = h.finalize();
    let mut bytes = [0u8; 32];
    bytes.copy_from_slice(&out);
    Hash256::new(bytes)
}

/// A precomputed domain separator.
///
/// Building a `Tag` hashes the tag string once; every subsequent hash reuses the
/// 64-byte prefix. Construct them as `static`s via [`std::sync::OnceLock`],
/// never in a loop.
#[derive(Debug, Clone)]
pub struct Tag {
    prefix: [u8; 64],
}

impl Tag {
    /// `prefix = SHA256(tag) || SHA256(tag)`
    pub fn new(tag: &[u8]) -> Self {
        let th = sha256(tag);
        let mut prefix = [0u8; 64];
        prefix[..32].copy_from_slice(th.as_bytes());
        prefix[32..].copy_from_slice(th.as_bytes());
        Tag { prefix }
    }

    /// `tagged(tag, data)`
    pub fn hash(&self, data: &[u8]) -> Hash256 {
        let mut h = Sha256::new();
        h.update(self.prefix);
        h.update(data);
        finish(h)
    }

    /// `tagged(tag, a || b)` without allocating a joined buffer.
    /// This is the merkle-branch hot path.
    pub fn hash2(&self, a: &[u8], b: &[u8]) -> Hash256 {
        let mut h = Sha256::new();
        h.update(self.prefix);
        h.update(a);
        h.update(b);
        finish(h)
    }

    /// Hash a sequence of chunks as if they were concatenated.
    pub fn hash_parts(&self, parts: &[&[u8]]) -> Hash256 {
        let mut h = Sha256::new();
        h.update(self.prefix);
        for p in parts {
            h.update(p);
        }
        finish(h)
    }
}

/// The complete set of domain separators used by the Zavion protocol.
///
/// # Versioning
///
/// Every tag ends in `/v1`. Changing what a hash covers — adding a field to the
/// signature payload, say — is a consensus change, and bumping the tag makes old
/// and new hashes provably distinct instead of silently incompatible.
///
/// # Adding a tag
///
/// Add it here, never inline at a call site. One list means one place to audit,
/// and the uniqueness test below makes an accidental duplicate a build failure.
pub mod tags {
    use super::Tag;
    use std::sync::OnceLock;

    macro_rules! define_tag {
        ($fn_name:ident, $const_name:ident, $s:literal, $doc:literal) => {
            #[doc = $doc]
            pub const $const_name: &[u8] = $s;

            #[doc = $doc]
            pub fn $fn_name() -> &'static Tag {
                static T: OnceLock<Tag> = OnceLock::new();
                T.get_or_init(|| Tag::new($s))
            }
        };
    }

    define_tag!(
        txid,
        TXID,
        b"Zavion/TxId/v1",
        "Identifier of a transaction: `tagged(TXID, serialize(tx))`."
    );
    define_tag!(
        sighash,
        SIGHASH,
        b"Zavion/SigHash/v1",
        "The message a transaction signature actually covers. MUST differ from TXID, or a signature could be replayed as a different object."
    );
    define_tag!(
        block_header,
        BLOCK_HEADER,
        b"Zavion/BlockHeader/v1",
        "Non-proof-of-work identity of a block header."
    );
    define_tag!(
        merkle_leaf,
        MERKLE_LEAF,
        b"Zavion/MerkleLeaf/v1",
        "Merkle tree leaf. Distinct from MERKLE_BRANCH — this is the second-preimage defence."
    );
    define_tag!(
        merkle_branch,
        MERKLE_BRANCH,
        b"Zavion/MerkleBranch/v1",
        "Merkle tree internal node."
    );
    define_tag!(
        merkle_empty,
        MERKLE_EMPTY,
        b"Zavion/MerkleEmpty/v1",
        "Root of the empty merkle tree. A real constant, not zero."
    );
    define_tag!(
        address,
        ADDRESS,
        b"Zavion/Address/v1",
        "Derives an address payload from an Ed25519 public key."
    );
    define_tag!(
        keystore_aad,
        KEYSTORE_AAD,
        b"Zavion/KeystoreAAD/v1",
        "Associated data binding an encrypted keystore to its metadata."
    );

    /// Every tag string, for the uniqueness test and for documentation tooling.
    pub const ALL: &[&[u8]] = &[
        TXID,
        SIGHASH,
        BLOCK_HEADER,
        MERKLE_LEAF,
        MERKLE_BRANCH,
        MERKLE_EMPTY,
        ADDRESS,
        KEYSTORE_AAD,
    ];
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::collections::HashSet;

    #[test]
    fn sha256_matches_known_vectors() {
        assert_eq!(
            sha256(b"abc").to_hex(),
            "ba7816bf8f01cfea414140de5dae2223b00361a396177a9cb410ff61f20015ad"
        );
        assert_eq!(
            sha256(b"").to_hex(),
            "e3b0c44298fc1c149afbf4c8996fb92427ae41e4649b934ca495991b7852b855"
        );
    }

    #[test]
    fn sha256d_is_sha256_applied_twice() {
        let once = sha256(b"zavion");
        let twice = sha256(once.as_bytes());
        assert_eq!(sha256d(b"zavion"), twice);
    }

    #[test]
    fn sha256d_matches_bitcoin_genesis_merkle_root() {
        // Bitcoin's genesis coinbase transaction, hashed with double-SHA-256,
        // must give the known genesis merkle root. This anchors our sha256d
        // against 17 years of public record rather than against ourselves.
        //
        // Note the byte reversal: Bitcoin *displays* hashes little-endian.
        // Zavion does not — see zavion_primitives::Hash256.
        let tx_hex = "0100000001000000000000000000000000000000000000000000000000000000000000\
                      0000ffffffff4d04ffff001d0104455468652054696d65732030332f4a616e2f323030\
                      39204368616e63656c6c6f72206f6e206272696e6b206f66207365636f6e6420626169\
                      6c6f757420666f722062616e6b73ffffffff0100f2052a01000000434104678afdb0fe\
                      5548271967f1a67130b7105cd6a828e03909a67962e0ea1f61deb649f6bc3f4cef38c4\
                      f35504e51ec112de5c384df7ba0b8d578a4c702b6bf11d5fac00000000";
        let tx = hex::decode(tx_hex).unwrap();
        let mut got = sha256d(&tx).to_bytes();
        got.reverse(); // convert to Bitcoin's display order
        assert_eq!(
            hex::encode(got),
            "4a5e1e4baab89f3a32518a88c31bc87f618f76673e2cc77ab2127b7afdeda33b"
        );
    }

    #[test]
    fn tagged_hash_differs_from_bare_hash() {
        let m = b"same bytes";
        assert_ne!(tags::txid().hash(m), sha256(m));
    }

    #[test]
    fn different_tags_give_different_hashes_for_identical_input() {
        // The entire point of domain separation, stated as a test.
        let m = b"identical message bytes";
        let mut seen = HashSet::new();
        for tag_bytes in tags::ALL {
            let h = Tag::new(tag_bytes).hash(m);
            assert!(
                seen.insert(h),
                "two domain tags collide on the same input: {:?}",
                core::str::from_utf8(tag_bytes)
            );
        }
        assert_eq!(seen.len(), tags::ALL.len());
    }

    #[test]
    fn all_tag_strings_are_unique() {
        // A copy-paste duplicate here would silently merge two domains.
        let set: HashSet<&[u8]> = tags::ALL.iter().copied().collect();
        assert_eq!(set.len(), tags::ALL.len(), "duplicate tag string");
    }

    #[test]
    fn tag_prefix_is_exactly_one_compression_block() {
        // 64 bytes is what makes tagged hashing length-extension safe for free.
        let t = Tag::new(b"anything");
        assert_eq!(t.prefix.len(), 64);
        assert_eq!(&t.prefix[..32], &t.prefix[32..]);
    }

    #[test]
    fn tagged_hash_definition_is_bip340_shaped() {
        // tagged(tag, m) == SHA256(SHA256(tag) || SHA256(tag) || m)
        let tag = b"Zavion/TxId/v1";
        let th = sha256(tag);
        let mut manual = Vec::new();
        manual.extend_from_slice(th.as_bytes());
        manual.extend_from_slice(th.as_bytes());
        manual.extend_from_slice(b"payload");
        assert_eq!(tags::txid().hash(b"payload"), sha256(&manual));
    }

    #[test]
    fn hash2_equals_hashing_the_concatenation() {
        let t = Tag::new(b"test");
        let a = [1u8; 32];
        let b = [2u8; 32];
        let mut joined = Vec::new();
        joined.extend_from_slice(&a);
        joined.extend_from_slice(&b);
        assert_eq!(t.hash2(&a, &b), t.hash(&joined));
        assert_eq!(t.hash_parts(&[&a, &b]), t.hash(&joined));
    }

    #[test]
    fn hash2_is_not_commutative() {
        // Order must matter, or left/right merkle siblings would be swappable
        // and every merkle proof would accept a mirrored tree.
        let t = Tag::new(b"test");
        let a = [1u8; 32];
        let b = [2u8; 32];
        assert_ne!(t.hash2(&a, &b), t.hash2(&b, &a));
    }

    #[test]
    fn tags_are_cheap_to_reuse() {
        // OnceLock means repeated calls return the same instance.
        let p1 = tags::txid() as *const Tag;
        let p2 = tags::txid() as *const Tag;
        assert!(std::ptr::eq(p1, p2));
    }
}
