//! SHA-256, written from scratch, for learning and for differential testing.
//!
//! # Read this before you use it
//!
//! **This implementation is not used in production paths.** [`crate::hash`]
//! calls the audited, SIMD-accelerated `sha2` crate. This module exists so that
//! (a) you understand exactly what SHA-256 does, and (b) the test suite can
//! cross-check the two implementations against each other on thousands of
//! inputs. Two independent implementations agreeing is strong evidence both are
//! right; one implementation agreeing with itself is evidence of nothing.
//!
//! Rolling your own crypto for *deployment* is a famously bad idea. Rolling your
//! own for *understanding*, then deploying the audited one, is how you actually
//! learn the field.
//!
//! # What SHA-256 is
//!
//! A Merkle–Damgård construction: chop the message into 512-bit blocks, and fold
//! each block into a 256-bit state with a compression function.
//!
//! ```text
//!   message ──► pad to a multiple of 512 bits ──► B0 B1 B2 ... Bn
//!
//!        IV ──►┌───┐   ┌───┐   ┌───┐
//!              │ f │──►│ f │──►│ f │──► ... ──► digest
//!              └───┘   └───┘   └───┘
//!                ▲       ▲       ▲
//!                B0      B1      B2
//! ```
//!
//! ## The padding
//!
//! Append `0x80`, then zeros, then the original message length in **bits** as a
//! 64-bit big-endian integer, so the total is a multiple of 64 bytes. Encoding
//! the length is what stops `H("a")` and `H("a\x80\x00...")` colliding trivially.
//!
//! ## The compression function
//!
//! Expand the 16 words of the block into 64 with a recurrence, then run 64
//! rounds mixing eight working registers with the round constants `K`. `K[i]` is
//! the first 32 bits of the fractional part of the cube root of the i-th prime —
//! a "nothing-up-my-sleeve" number, chosen so nobody can claim the designers
//! picked constants that hide a backdoor.
//!
//! ```text
//!   round i:
//!     Σ1 = (e>>>6) ^ (e>>>11) ^ (e>>>25)
//!     ch = (e & f) ^ (!e & g)                <- "choose": e selects f or g
//!     T1 = h + Σ1 + ch + K[i] + W[i]
//!     Σ0 = (a>>>2) ^ (a>>>13) ^ (a>>>22)
//!     maj= (a&b) ^ (a&c) ^ (b&c)             <- "majority" bit-wise vote
//!     T2 = Σ0 + maj
//!     h=g  g=f  f=e  e=d+T1  d=c  c=b  b=a  a=T1+T2
//! ```
//!
//! Every addition is mod 2^32 — hence `wrapping_add` everywhere. This is also
//! why `overflow-checks = true` in our release profile is safe: we never rely on
//! accidental wrapping, we always say `wrapping_add` when we mean it.
//!
//! # Length extension — the property that shapes our whole hashing design
//!
//! Because the digest *is* the internal state after the last block, anyone who
//! knows `H(m)` and `len(m)` can compute `H(m || padding || suffix)` **without
//! knowing `m`**. That is why [`crate::hash::tagged`] exists and why raw
//! `sha256(secret || message)` must never be used as a MAC.

/// SHA-256 round constants: first 32 bits of the fractional parts of the cube
/// roots of the first 64 primes (2, 3, 5, 7, 11, ...).
const K: [u32; 64] = [
    0x428a2f98, 0x71374491, 0xb5c0fbcf, 0xe9b5dba5, 0x3956c25b, 0x59f111f1, 0x923f82a4, 0xab1c5ed5,
    0xd807aa98, 0x12835b01, 0x243185be, 0x550c7dc3, 0x72be5d74, 0x80deb1fe, 0x9bdc06a7, 0xc19bf174,
    0xe49b69c1, 0xefbe4786, 0x0fc19dc6, 0x240ca1cc, 0x2de92c6f, 0x4a7484aa, 0x5cb0a9dc, 0x76f988da,
    0x983e5152, 0xa831c66d, 0xb00327c8, 0xbf597fc7, 0xc6e00bf3, 0xd5a79147, 0x06ca6351, 0x14292967,
    0x27b70a85, 0x2e1b2138, 0x4d2c6dfc, 0x53380d13, 0x650a7354, 0x766a0abb, 0x81c2c92e, 0x92722c85,
    0xa2bfe8a1, 0xa81a664b, 0xc24b8b70, 0xc76c51a3, 0xd192e819, 0xd6990624, 0xf40e3585, 0x106aa070,
    0x19a4c116, 0x1e376c08, 0x2748774c, 0x34b0bcb5, 0x391c0cb3, 0x4ed8aa4a, 0x5b9cca4f, 0x682e6ff3,
    0x748f82ee, 0x78a5636f, 0x84c87814, 0x8cc70208, 0x90befffa, 0xa4506ceb, 0xbef9a3f7, 0xc67178f2,
];

/// Initial state: first 32 bits of the fractional parts of the square roots of
/// the first 8 primes.
const H0: [u32; 8] = [
    0x6a09e667, 0xbb67ae85, 0x3c6ef372, 0xa54ff53a, 0x510e527f, 0x9b05688c, 0x1f83d9ab, 0x5be0cd19,
];

/// Compute SHA-256 the slow, obvious, readable way.
pub fn sha256_reference(message: &[u8]) -> [u8; 32] {
    let mut state = H0;

    // ---- padding ----------------------------------------------------------
    // 0x80, then zeros, then the bit length as big-endian u64, so that the
    // total length is a multiple of 64 bytes.
    let bit_len = (message.len() as u64).wrapping_mul(8);
    let mut padded = Vec::with_capacity(message.len() + 72);
    padded.extend_from_slice(message);
    padded.push(0x80);
    while padded.len() % 64 != 56 {
        padded.push(0x00);
    }
    padded.extend_from_slice(&bit_len.to_be_bytes());
    debug_assert_eq!(padded.len() % 64, 0);

    // ---- compress each 512-bit block --------------------------------------
    for block in padded.chunks_exact(64) {
        compress(&mut state, block);
    }

    let mut out = [0u8; 32];
    for (i, word) in state.iter().enumerate() {
        out[i * 4..i * 4 + 4].copy_from_slice(&word.to_be_bytes());
    }
    out
}

/// Fold one 64-byte block into the 256-bit state.
fn compress(state: &mut [u32; 8], block: &[u8]) {
    // ---- message schedule: 16 words in, 64 words out ----------------------
    let mut w = [0u32; 64];
    for i in 0..16 {
        w[i] = u32::from_be_bytes([
            block[4 * i],
            block[4 * i + 1],
            block[4 * i + 2],
            block[4 * i + 3],
        ]);
    }
    for i in 16..64 {
        let s0 = w[i - 15].rotate_right(7) ^ w[i - 15].rotate_right(18) ^ (w[i - 15] >> 3);
        let s1 = w[i - 2].rotate_right(17) ^ w[i - 2].rotate_right(19) ^ (w[i - 2] >> 10);
        w[i] = w[i - 16]
            .wrapping_add(s0)
            .wrapping_add(w[i - 7])
            .wrapping_add(s1);
    }

    // ---- 64 rounds --------------------------------------------------------
    let (mut a, mut b, mut c, mut d) = (state[0], state[1], state[2], state[3]);
    let (mut e, mut f, mut g, mut h) = (state[4], state[5], state[6], state[7]);

    for i in 0..64 {
        let big_s1 = e.rotate_right(6) ^ e.rotate_right(11) ^ e.rotate_right(25);
        let ch = (e & f) ^ ((!e) & g);
        let t1 = h
            .wrapping_add(big_s1)
            .wrapping_add(ch)
            .wrapping_add(K[i])
            .wrapping_add(w[i]);
        let big_s0 = a.rotate_right(2) ^ a.rotate_right(13) ^ a.rotate_right(22);
        let maj = (a & b) ^ (a & c) ^ (b & c);
        let t2 = big_s0.wrapping_add(maj);

        h = g;
        g = f;
        f = e;
        e = d.wrapping_add(t1);
        d = c;
        c = b;
        b = a;
        a = t1.wrapping_add(t2);
    }

    // ---- feed-forward: add the working registers back into the state ------
    // This addition is what makes the compression function one-way. Without it
    // the rounds would be invertible and the whole thing would be a permutation.
    state[0] = state[0].wrapping_add(a);
    state[1] = state[1].wrapping_add(b);
    state[2] = state[2].wrapping_add(c);
    state[3] = state[3].wrapping_add(d);
    state[4] = state[4].wrapping_add(e);
    state[5] = state[5].wrapping_add(f);
    state[6] = state[6].wrapping_add(g);
    state[7] = state[7].wrapping_add(h);
}

#[cfg(test)]
mod tests {
    use super::*;
    use sha2::{Digest, Sha256};

    fn hex(b: &[u8]) -> String {
        hex::encode(b)
    }

    #[test]
    fn nist_published_vectors() {
        // The canonical FIPS 180-4 examples.
        assert_eq!(
            hex(&sha256_reference(b"")),
            "e3b0c44298fc1c149afbf4c8996fb92427ae41e4649b934ca495991b7852b855"
        );
        assert_eq!(
            hex(&sha256_reference(b"abc")),
            "ba7816bf8f01cfea414140de5dae2223b00361a396177a9cb410ff61f20015ad"
        );
        assert_eq!(
            hex(&sha256_reference(
                b"abcdbcdecdefdefgefghfghighijhijkijkljklmklmnlmnomnopnopq"
            )),
            "248d6a61d20638b8e5c026930c3e6039a33ce45964ff2167f6ecedd419db06c1"
        );
    }

    #[test]
    fn million_a_vector() {
        // FIPS 180-4's long-message test: one million 'a' characters.
        // Exercises multi-block processing and the 64-bit length field.
        let msg = vec![b'a'; 1_000_000];
        assert_eq!(
            hex(&sha256_reference(&msg)),
            "cdc76e5c9914fb9281a1c7e284d73e67f1809a48a497200e046d39ccc7112cd0"
        );
    }

    #[test]
    fn matches_the_audited_implementation_across_every_padding_boundary() {
        // Lengths 0..200 cover: empty, sub-block, exactly one block, the
        // awkward 55/56/57-byte cases where the length field forces an extra
        // block, and multi-block messages.
        for len in 0..200usize {
            let msg: Vec<u8> = (0..len)
                .map(|i| (i.wrapping_mul(31) ^ 0xa5) as u8)
                .collect();
            let mine = sha256_reference(&msg);
            let theirs: [u8; 32] = {
                let mut h = Sha256::new();
                h.update(&msg);
                let out = h.finalize();
                let mut a = [0u8; 32];
                a.copy_from_slice(&out);
                a
            };
            assert_eq!(mine, theirs, "mismatch at length {len}");
        }
    }

    #[test]
    fn matches_the_audited_implementation_on_pseudorandom_inputs() {
        // A cheap deterministic PRNG (xorshift64*) so the sweep is reproducible
        // — a flaky crypto test is worse than no test.
        let mut state: u64 = 0x2545F4914F6CDD1D;
        let mut next = || {
            state ^= state << 13;
            state ^= state >> 7;
            state ^= state << 17;
            state
        };
        for _ in 0..2000 {
            let len = (next() % 300) as usize;
            let msg: Vec<u8> = (0..len).map(|_| (next() & 0xff) as u8).collect();
            let mine = sha256_reference(&msg);
            let mut h = Sha256::new();
            h.update(&msg);
            let out = h.finalize();
            assert_eq!(&mine[..], &out[..], "mismatch on {} byte input", msg.len());
        }
    }

    #[test]
    fn avalanche_one_bit_changes_about_half_the_output() {
        // Not a proof of security, but a sanity check that the diffusion is
        // working: flipping one input bit should change ~128 of 256 output bits.
        let base = b"zavion network genesis".to_vec();
        let h1 = sha256_reference(&base);
        let mut flipped = base.clone();
        flipped[0] ^= 0x01;
        let h2 = sha256_reference(&flipped);

        let diff: u32 = h1
            .iter()
            .zip(h2.iter())
            .map(|(a, b)| (a ^ b).count_ones())
            .sum();
        assert!(
            (96..=160).contains(&diff),
            "avalanche looks wrong: {diff} bits differed out of 256"
        );
    }
}
