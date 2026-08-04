//! Step 2.7 — the official BIP-39 test vectors.
//!
//! # Why this file exists
//!
//! Every other test in this crate checks that the code agrees with *us*: with
//! a hand-computed example, with its own inverse, with a property we decided
//! should hold. All of those pass just as happily on a self-consistently wrong
//! implementation. Reverse the bit order, take the checksum from the bottom of
//! the hash instead of the top, use SHA-512 for the checksum, forget the
//! `"mnemonic"` salt prefix — each of those produces a wallet format that round
//! trips perfectly and is readable by nobody.
//!
//! This file is the one that cannot be satisfied that way. The vectors are a
//! public artifact published with the specification in 2013, and the only way
//! to match them is to be right in the same way everyone else is right.
//!
//! It is the same instinct as pinning `sha256d` to Bitcoin's genesis merkle
//! root, and the same instinct as [`zavion_crypto::wordlist::ENGLISH_SHA256`].
//!
//! # What is checked
//!
//! Each vector is `[entropy_hex, phrase, seed_hex, xprv]`, with the passphrase
//! `"TREZOR"` throughout. All three directions we implement are checked:
//!
//! ```text
//!   entropy --from_entropy--> phrase --to_seed("TREZOR")--> seed
//!           <---to_entropy---        <--from_phrase--
//! ```
//!
//! The fourth field is a BIP-32 extended private key. It is deliberately
//! *unused* here and deliberately not deleted: it is the vector for phase 3's
//! HD derivation, and the file is pinned by digest, so it must stay byte-exact.
//!
//! # The file
//!
//! `tests/data/bip39-vectors.json` is `vectors.json` from `trezor/python-mnemonic`,
//! byte for byte, all twelve languages. Only `english` is read — Zavion ships
//! one wordlist — but the file is not trimmed, because a trimmed file cannot be
//! checked against a published digest, and an unverifiable test vector is just
//! an opinion with extra steps.

use zavion_crypto::bip39::{Mnemonic, WordCount};
use zavion_crypto::{sha256, wordlist};

/// The vectors file, embedded at compile time for the same reasons the wordlist
/// is: no runtime file access, no path assumptions, no way for the test to pass
/// against a file that is not the one in the repo.
const VECTORS_JSON: &str = include_str!("data/bip39-vectors.json");

/// SHA-256 of `vectors.json` as published.
///
/// Pinned so that "the vectors changed" is a loud failure rather than a silent
/// weakening of every test in this file. If this ever fails, do **not** update
/// the constant — find out what rewrote the file. On this machine the likely
/// culprit is line endings; `.gitattributes` pins `eol=lf` to prevent it.
const VECTORS_SHA256: &str = "fa3b937b7cff9c9b8ecd3aa011faeb8d6dd67993174b72326e83f4de8fdb30f8";

/// The passphrase every seed in the file was derived with.
const VECTOR_PASSPHRASE: &str = "TREZOR";

struct Vector {
    entropy: Vec<u8>,
    phrase: String,
    seed_hex: String,
}

fn english_vectors() -> Vec<Vector> {
    let root: serde_json::Value = serde_json::from_str(VECTORS_JSON).expect("vectors.json is JSON");
    let rows = root["english"].as_array().expect("an `english` array");
    rows.iter()
        .map(|row| Vector {
            entropy: hex::decode(row[0].as_str().unwrap()).expect("field 0 is hex entropy"),
            phrase: row[1].as_str().expect("field 1 is the phrase").to_string(),
            seed_hex: row[2].as_str().expect("field 2 is the seed").to_string(),
        })
        .collect()
}

#[test]
fn bip39_vectors_file_matches_the_published_digest() {
    assert!(
        !VECTORS_JSON.contains('\r'),
        "vectors.json contains CR — line endings were rewritten on checkout"
    );
    assert_eq!(
        sha256(VECTORS_JSON.as_bytes()).to_hex(),
        VECTORS_SHA256,
        "the embedded vectors are not the published ones"
    );
}

#[test]
fn bip39_vectors_are_all_present_and_well_formed() {
    // If a parsing change silently produced an empty list, every test below
    // would pass by vacuity. Assert the shape before trusting the contents.
    let vectors = english_vectors();
    assert_eq!(vectors.len(), 24, "expected 24 English vectors");

    for v in &vectors {
        let count = WordCount::from_entropy_len(v.entropy.len())
            .unwrap_or_else(|e| panic!("vector has a bad entropy length: {e}"));
        assert_eq!(v.phrase.split(' ').count(), count.words());
        assert_eq!(v.seed_hex.len(), 128, "a seed is 64 bytes = 128 hex chars");
        for word in v.phrase.split(' ') {
            assert!(wordlist::index_of(word).is_some(), "`{word}` is not a word");
        }
    }

    // What the published file actually covers, stated so the gap is visible
    // instead of assumed away: the 24 vectors cycle through 128, 192 and 256
    // bits of entropy — eight each — and never use 160 or 224.
    //
    // So 15- and 21-word phrases have NO external anchor anywhere in this
    // project. Their packing is covered by `single_set_bit_lands_in_exactly_one_word`
    // and their round trip by `roundtrip.rs`, but if BIP-39 meant something
    // different by those two sizes, nothing here would notice. That is a real
    // limit of this test file and not a thing to paper over.
    let covered: Vec<usize> = WordCount::ALL
        .into_iter()
        .filter(|c| vectors.iter().any(|v| v.entropy.len() == c.entropy_bytes()))
        .map(WordCount::words)
        .collect();
    assert_eq!(
        covered,
        vec![12, 18, 24],
        "the vector file's coverage changed"
    );

    for words in [12usize, 18, 24] {
        let n = vectors
            .iter()
            .filter(|v| v.phrase.split(' ').count() == words)
            .count();
        assert_eq!(n, 8, "expected 8 vectors at {words} words");
    }
}

#[test]
fn bip39_vectors_entropy_produces_the_published_phrase() {
    for v in english_vectors() {
        let m = Mnemonic::from_entropy(&v.entropy).expect("vector entropy is a legal length");
        assert_eq!(
            *m.phrase(),
            v.phrase,
            "wrong phrase for entropy {}",
            hex::encode(&v.entropy)
        );
    }
}

#[test]
fn bip39_vectors_phrase_recovers_the_published_entropy() {
    for v in english_vectors() {
        let m = Mnemonic::from_phrase(&v.phrase).expect("a published phrase must validate");
        assert_eq!(
            *m.to_entropy(),
            v.entropy,
            "wrong entropy recovered from a published phrase"
        );
    }
}

#[test]
fn bip39_vectors_phrase_stretches_to_the_published_seed() {
    // The step that pins PBKDF2-HMAC-SHA512, 2048 rounds, 64 bytes, and the
    // `"mnemonic" + passphrase` salt all at once. Get any one of the four wrong
    // and every line here fails.
    for v in english_vectors() {
        let m = Mnemonic::from_phrase(&v.phrase).unwrap();
        assert_eq!(
            *m.to_seed(VECTOR_PASSPHRASE).to_hex(),
            v.seed_hex,
            "wrong seed for a published phrase"
        );
    }
}

#[test]
fn bip39_vectors_survive_the_whole_pipeline() {
    // End to end in one line each, which is how a wallet actually uses this:
    // bytes in, phrase on paper, phrase typed back, same seed out.
    for v in english_vectors() {
        let generated = Mnemonic::from_entropy(&v.entropy).unwrap();
        let restored = Mnemonic::from_phrase(&generated.phrase()).unwrap();

        assert_eq!(generated, restored);
        assert_eq!(*restored.to_entropy(), v.entropy);
        assert_eq!(*restored.to_seed(VECTOR_PASSPHRASE).to_hex(), v.seed_hex);
    }
}

#[test]
fn bip39_vectors_do_not_pass_under_a_different_passphrase() {
    // Negative control. Without this, an implementation that ignored the
    // passphrase entirely could still be made to pass the tests above by
    // hard-coding the wrong thing — and would then derive the same wallet for
    // every user who used a 25th word.
    for v in english_vectors() {
        let m = Mnemonic::from_phrase(&v.phrase).unwrap();
        assert_ne!(*m.to_seed("").to_hex(), v.seed_hex);
        assert_ne!(*m.to_seed("trezor").to_hex(), v.seed_hex); // case matters
        assert_ne!(*m.to_seed("TREZOR ").to_hex(), v.seed_hex); // so does space
    }
}
