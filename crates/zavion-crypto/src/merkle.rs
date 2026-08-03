//! Merkle trees — RFC 6962 shaped, with domain-separated leaves and branches.
//!
//! # What a merkle tree buys you
//!
//! A block header is 100-ish bytes but commits to megabytes of transactions,
//! via one 32-byte root. Anyone can then prove *"transaction T is in block B"*
//! with `log2(n)` hashes instead of the whole block. A phone can verify a
//! payment against 40,000 transactions with 16 hashes and no trust.
//!
//! ```text
//!                        root
//!                     ╱        ╲
//!                 ╱                ╲
//!             n01                    n23
//!            ╱   ╲                  ╱   ╲
//!          L0     L1              L2     L3
//!          │      │               │      │
//!         tx0    tx1             tx2    tx3
//!
//!   proof that tx2 is in the tree = [ L3, n01 ]
//!   verify: branch( branch(L2, L3), ... ) wait — no:
//!           h = L2
//!           h = branch(h, L3)     <- tx2 is the LEFT child at this level
//!           h = branch(n01, h)    <- that subtree is the RIGHT child above
//!           h == root ?
//! ```
//!
//! # Two design decisions that differ from Bitcoin, both deliberate
//!
//! ## 1. Leaves and branches are hashed with different domain tags
//!
//! Bitcoin computes `H(left || right)` for internal nodes and uses the raw txid
//! for leaves. Since a txid is 32 bytes, an internal node's preimage is 64
//! bytes — and a 64-byte *transaction* is a legal thing to construct. An
//! attacker can therefore build a transaction whose bytes are simultaneously a
//! valid internal node, and hand a light client a merkle proof for a
//! transaction that was never in the block. Tagging leaves and branches
//! separately makes the two preimage spaces provably disjoint.
//!
//! ## 2. Odd nodes are NOT duplicated
//!
//! Bitcoin duplicates the last hash when a level has an odd count. That means
//! the leaf lists `[a, b, c]` and `[a, b, c, c]` produce the **same root**. An
//! attacker can take a valid block, duplicate its last transaction, and produce
//! a different block with the same merkle root and the same block hash. Nodes
//! that reject the malformed version cache the block *hash* as invalid, and then
//! refuse the honest block too. That is CVE-2012-2459, a network-wide denial of
//! service, and it lay undiscovered in Bitcoin for three years.
//!
//! We use RFC 6962's rule instead: split at the largest power of two strictly
//! below `n`. Every leaf count has exactly one tree shape, and nothing is ever
//! duplicated.
//!
//! ```text
//!   n = 5  ->  split at 4
//!
//!                    root
//!                  ╱      ╲
//!             (0..4)      (4..5)
//!             ╱    ╲          │
//!        (0..2)   (2..4)     L4
//!         ╱  ╲     ╱  ╲
//!        L0  L1   L2  L3
//! ```

use serde::{Deserialize, Serialize};
use zavion_primitives::Hash256;

use crate::hash::tags;

/// Root of the empty tree.
///
/// A real, tag-derived constant — deliberately not `Hash256::ZERO`. If the empty
/// root were zero, a header field left uninitialised would look like a valid
/// commitment to "no transactions".
pub fn empty_root() -> Hash256 {
    tags::merkle_empty().hash(b"")
}

/// `leaf(x) = tagged(MERKLE_LEAF, x)`
pub fn leaf_hash(item: &Hash256) -> Hash256 {
    tags::merkle_leaf().hash(item.as_bytes())
}

/// `branch(l, r) = tagged(MERKLE_BRANCH, l || r)`
pub fn branch_hash(left: &Hash256, right: &Hash256) -> Hash256 {
    tags::merkle_branch().hash2(left.as_bytes(), right.as_bytes())
}

/// Largest power of two strictly less than `n`. Requires `n >= 2`.
#[inline]
fn split_point(n: usize) -> usize {
    debug_assert!(n >= 2);
    // For n >= 2, the highest set bit of (n-1) is the answer.
    1usize << (usize::BITS - 1 - (n - 1).leading_zeros())
}

/// Merkle root over a list of item hashes (transaction ids, typically).
pub fn merkle_root(items: &[Hash256]) -> Hash256 {
    if items.is_empty() {
        return empty_root();
    }
    root_of(items)
}

fn root_of(items: &[Hash256]) -> Hash256 {
    match items.len() {
        1 => leaf_hash(&items[0]),
        n => {
            let k = split_point(n);
            branch_hash(&root_of(&items[..k]), &root_of(&items[k..]))
        }
    }
}

/// An inclusion proof: enough sibling hashes to recompute the root from a leaf.
///
/// `siblings` are ordered **top-down** (root side first). The left/right
/// decisions are *not* stored — they are recomputed from `index` and `total`
/// during verification. Storing them would let an attacker supply a path that
/// disagrees with the claimed index, which is a whole extra thing to validate;
/// deriving them makes that class of forgery unrepresentable.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct MerkleProof {
    /// Position of the proved leaf.
    pub index: u64,
    /// Total leaves in the tree. Part of the proof because the tree's *shape*
    /// depends on it — the same index in a different-sized tree is a different
    /// path.
    pub total: u64,
    /// Sibling hashes, root side first.
    pub siblings: Vec<Hash256>,
}

impl MerkleProof {
    /// Number of hashes the verifier must compute.
    pub fn depth(&self) -> usize {
        self.siblings.len()
    }
}

/// Produce an inclusion proof for `items[index]`.
///
/// Returns `None` if the index is out of range.
///
/// Cost is O(n): at each level we hash the sibling subtree, and the sibling
/// subtrees exactly partition everything outside the path. If you need proofs
/// for many leaves of the same tree, build the tree once instead of calling
/// this in a loop.
pub fn merkle_proof(items: &[Hash256], index: usize) -> Option<MerkleProof> {
    if index >= items.len() {
        return None;
    }
    let mut siblings = Vec::new();
    collect(items, index, &mut siblings);
    Some(MerkleProof {
        index: index as u64,
        total: items.len() as u64,
        siblings,
    })
}

fn collect(items: &[Hash256], index: usize, out: &mut Vec<Hash256>) {
    if items.len() == 1 {
        return;
    }
    let k = split_point(items.len());
    if index < k {
        out.push(root_of(&items[k..]));
        collect(&items[..k], index, out);
    } else {
        out.push(root_of(&items[..k]));
        collect(&items[k..], index - k, out);
    }
}

/// The path of left/right decisions from root to leaf, derived purely from the
/// index and the leaf count. `true` = the leaf is in the LEFT subtree here.
fn directions(mut index: u64, mut total: u64) -> Vec<bool> {
    let mut dirs = Vec::new();
    while total > 1 {
        let k = split_point(total as usize) as u64;
        if index < k {
            dirs.push(true);
            total = k;
        } else {
            dirs.push(false);
            index -= k;
            total -= k;
        }
    }
    dirs
}

/// Verify that `item` sits at `proof.index` in a tree of `proof.total` leaves
/// whose root is `root`.
///
/// Returns `false` for every malformed proof rather than erroring — a verifier
/// exposed to untrusted proofs should have exactly one failure mode.
pub fn verify_proof(root: &Hash256, item: &Hash256, proof: &MerkleProof) -> bool {
    if proof.total == 0 || proof.index >= proof.total {
        return false;
    }
    let dirs = directions(proof.index, proof.total);
    // A proof with the wrong number of siblings for the claimed tree shape is
    // rejected outright — this is what stops a short proof from "succeeding"
    // against a small subtree root.
    if dirs.len() != proof.siblings.len() {
        return false;
    }

    let mut h = leaf_hash(item);
    for (is_left, sibling) in dirs.iter().rev().zip(proof.siblings.iter().rev()) {
        h = if *is_left {
            branch_hash(&h, sibling)
        } else {
            branch_hash(sibling, &h)
        };
    }
    h == *root
}

#[cfg(test)]
mod tests {
    use super::*;

    fn h(n: u8) -> Hash256 {
        Hash256::new([n; 32])
    }

    fn items(n: usize) -> Vec<Hash256> {
        (0..n).map(|i| h(i as u8)).collect()
    }

    #[test]
    fn split_points_are_powers_of_two_below_n() {
        assert_eq!(split_point(2), 1);
        assert_eq!(split_point(3), 2);
        assert_eq!(split_point(4), 2);
        assert_eq!(split_point(5), 4);
        assert_eq!(split_point(8), 4);
        assert_eq!(split_point(9), 8);
        assert_eq!(split_point(1000), 512);
        for n in 2..2000usize {
            let k = split_point(n);
            assert!(k.is_power_of_two(), "n={n} k={k}");
            assert!(k < n, "n={n} k={k}");
            assert!(k * 2 >= n, "n={n} k={k}");
        }
    }

    #[test]
    fn empty_tree_has_a_real_nonzero_root() {
        let r = merkle_root(&[]);
        assert_eq!(r, empty_root());
        assert!(!r.is_zero(), "empty root must not be all zeros");
    }

    #[test]
    fn single_leaf_root_is_the_leaf_hash() {
        assert_eq!(merkle_root(&[h(1)]), leaf_hash(&h(1)));
        // ...and NOT the bare item, which would confuse leaves with branches.
        assert_ne!(merkle_root(&[h(1)]), h(1));
    }

    #[test]
    fn two_leaves_compose_as_expected() {
        let root = merkle_root(&items(2));
        assert_eq!(root, branch_hash(&leaf_hash(&h(0)), &leaf_hash(&h(1))));
    }

    #[test]
    fn cve_2012_2459_duplicate_last_leaf_changes_the_root() {
        // Bitcoin's odd-node duplication makes these two lists collide.
        // Ours must not.
        let three = vec![h(1), h(2), h(3)];
        let four_with_dup = vec![h(1), h(2), h(3), h(3)];
        assert_ne!(
            merkle_root(&three),
            merkle_root(&four_with_dup),
            "duplicating the last leaf must change the root"
        );
    }

    #[test]
    fn leaf_and_branch_domains_are_disjoint() {
        // The second-preimage defence. A 64-byte "transaction" whose bytes are
        // a valid internal node must not hash to that node.
        let l = leaf_hash(&h(7));
        let r = leaf_hash(&h(8));
        let node = branch_hash(&l, &r);

        // Concatenate the two child hashes and treat them as leaf data.
        let mut joined = [0u8; 64];
        joined[..32].copy_from_slice(l.as_bytes());
        joined[32..].copy_from_slice(r.as_bytes());
        let as_leaf = tags::merkle_leaf().hash(&joined);

        assert_ne!(node, as_leaf, "leaf and branch domains collide");
    }

    #[test]
    fn root_is_order_sensitive() {
        assert_ne!(merkle_root(&[h(1), h(2)]), merkle_root(&[h(2), h(1)]));
    }

    #[test]
    fn root_is_deterministic() {
        let v = items(37);
        let r = merkle_root(&v);
        for _ in 0..10 {
            assert_eq!(merkle_root(&v), r);
        }
    }

    #[test]
    fn every_proof_verifies_for_every_tree_size() {
        // Exhaustive over shapes: powers of two, one either side, primes,
        // and everything small.
        for n in 1..=64usize {
            let v = items(n);
            let root = merkle_root(&v);
            for i in 0..n {
                let proof = merkle_proof(&v, i).expect("index in range");
                assert_eq!(proof.total, n as u64);
                assert!(
                    verify_proof(&root, &v[i], &proof),
                    "proof failed for leaf {i} of {n}"
                );
            }
        }
    }

    #[test]
    fn proof_depth_is_logarithmic() {
        for n in [1usize, 2, 4, 1000, 40_000] {
            let v = items((n % 251).max(1)); // keep the test cheap
            let proof = merkle_proof(&v, 0).unwrap();
            let bound = (usize::BITS - v.len().leading_zeros()) as usize;
            assert!(
                proof.depth() <= bound,
                "depth {} too large for {} leaves",
                proof.depth(),
                v.len()
            );
        }
    }

    #[test]
    fn proof_for_the_wrong_item_fails() {
        let v = items(9);
        let root = merkle_root(&v);
        let proof = merkle_proof(&v, 3).unwrap();
        assert!(verify_proof(&root, &v[3], &proof));
        assert!(!verify_proof(&root, &v[4], &proof), "wrong leaf accepted");
        assert!(
            !verify_proof(&root, &h(200), &proof),
            "absent leaf accepted"
        );
    }

    #[test]
    fn tampered_proofs_fail() {
        let v = items(16);
        let root = merkle_root(&v);
        let good = merkle_proof(&v, 5).unwrap();

        // Corrupt one sibling.
        for i in 0..good.siblings.len() {
            let mut bad = good.clone();
            bad.siblings[i] = h(0xff);
            assert!(!verify_proof(&root, &v[5], &bad), "corrupt sibling {i}");
        }

        // Claim a different index.
        let mut bad = good.clone();
        bad.index = 6;
        assert!(!verify_proof(&root, &v[5], &bad));

        // Claim a tree size that implies a different path shape.
        for wrong_total in [6u64, 32, 100] {
            let mut bad = good.clone();
            bad.total = wrong_total;
            assert!(
                !verify_proof(&root, &v[5], &bad),
                "accepted a proof claiming total={wrong_total}"
            );
        }

        // Truncate the path.
        let mut bad = good.clone();
        bad.siblings.pop();
        assert!(!verify_proof(&root, &v[5], &bad));

        // Extend the path.
        let mut bad = good.clone();
        bad.siblings.push(h(1));
        assert!(!verify_proof(&root, &v[5], &bad));
    }

    #[test]
    fn total_is_only_checked_through_the_path_shape_it_implies() {
        // A subtlety worth pinning down rather than being surprised by later.
        //
        // `total` influences verification through exactly one channel: the
        // sequence of left/right decisions it implies for `index`. Leaf 5 of a
        // 16-leaf tree lives in the left subtree covering leaves 0..8 — and
        // that subtree is byte-for-byte identical whether the whole tree has
        // 15 or 16 leaves. So the proof verifies under either claim.
        //
        // This is NOT a forgery vector. Verification recomputes the real root,
        // so no attacker can prove inclusion of anything not actually committed
        // to. What it does mean is that `total` must never be treated as
        // *attested data*. Code that needs the transaction count must read it
        // from the block header, which proof-of-work commits to — never infer
        // it from a proof it just verified.
        //
        // Rather than assert a hand-picked example, derive the rule: a lie
        // about `total` is caught precisely when it changes the path shape.
        let v = items(16);
        let root = merkle_root(&v);

        for index in [0usize, 5, 8, 12, 15] {
            let proof = merkle_proof(&v, index).unwrap();
            let true_dirs = directions(index as u64, 16);
            assert!(verify_proof(&root, &v[index], &proof));

            let mut equivalent_totals = Vec::new();
            for claimed in 1u64..80 {
                let mut lying = proof.clone();
                lying.total = claimed;
                let verified = verify_proof(&root, &v[index], &lying);
                let same_shape =
                    directions(index as u64, claimed) == true_dirs && (index as u64) < claimed;
                assert_eq!(
                    verified, same_shape,
                    "index {index}, claimed total {claimed}: \
                     verified={verified} but same_shape={same_shape}"
                );
                if verified && claimed != 16 {
                    equivalent_totals.push(claimed);
                }
            }
            // Sanity: for at least some indices there really are other totals
            // that are indistinguishable, which is the point of the test.
            if index == 5 {
                assert!(
                    !equivalent_totals.is_empty(),
                    "expected leaf 5 to be shape-equivalent under other totals"
                );
            }
        }
    }

    #[test]
    fn out_of_range_and_degenerate_proofs_are_refused() {
        let v = items(4);
        let root = merkle_root(&v);
        assert!(merkle_proof(&v, 4).is_none());
        assert!(merkle_proof(&[], 0).is_none());

        assert!(!verify_proof(
            &root,
            &v[0],
            &MerkleProof {
                index: 0,
                total: 0,
                siblings: vec![]
            }
        ));
        assert!(!verify_proof(
            &root,
            &v[0],
            &MerkleProof {
                index: 9,
                total: 4,
                siblings: vec![]
            }
        ));
    }

    #[test]
    fn a_subtree_root_cannot_masquerade_as_the_full_root() {
        // With 5 leaves the left subtree covers 4 of them. Its root must not
        // verify as the whole tree's root under any proof.
        let v = items(5);
        let full = merkle_root(&v);
        let left_subtree = merkle_root(&v[..4]);
        assert_ne!(full, left_subtree);

        let proof_in_subtree = merkle_proof(&v[..4], 1).unwrap();
        assert!(verify_proof(&left_subtree, &v[1], &proof_in_subtree));
        assert!(
            !verify_proof(&full, &v[1], &proof_in_subtree),
            "a proof from a subtree verified against the full root"
        );
    }

    #[test]
    fn changing_any_leaf_changes_the_root() {
        let v = items(20);
        let root = merkle_root(&v);
        for i in 0..v.len() {
            let mut w = v.clone();
            w[i] = h(0xfe);
            assert_ne!(merkle_root(&w), root, "leaf {i} did not affect the root");
        }
    }
}
