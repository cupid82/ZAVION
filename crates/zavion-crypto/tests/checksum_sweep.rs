//! Step 2.8 — the adversarial sweep.
//!
//! Take one valid mnemonic. Substitute **every** word in the list into **every**
//! position, one at a time, and see what the checksum actually catches.
//!
//! For 24 words that is `24 x 2048 = 49,152` phrases. Run in release: in debug
//! it is dominated by SHA-256 and takes long enough to be annoying.
//!
//! # The number this produces, and why it is that number
//!
//! Roughly **1 in 256** single-word substitutions survives — about 0.39%. The
//! reasoning is short and worth having:
//!
//! A 24-word phrase is 264 bits: 256 of entropy and 8 of checksum. Changing one
//! word changes 11 bits of that stream. For the first 23 positions those 11 bits
//! land entirely inside the entropy, so the phrase now carries the *old*
//! checksum byte over *new* entropy. The new `SHA-256(entropy)[0]` is, for all
//! practical purposes, a fresh uniform byte — so it matches the unchanged
//! checksum with probability `1/256`. Of the 2047 wrong words at each of those
//! positions, about eight slip through.
//!
//! The last position is different, and exactly so. Word 23 is bits 253..263: it
//! straddles the boundary, carrying the final 3 entropy bits *and* all 8
//! checksum bits. Each of the 8 possible 3-bit entropy tails pins one specific
//! entropy value, which pins one correct checksum byte, which pins one word. So
//! position 23 has **exactly 8** valid words — no probability involved — of
//! which 7 are not the original.
//!
//! Expected survivors: `23 x 2047/256 + 7 ~= 191`, out of 49,128 real
//! substitutions. That is the ~0.39% this test asserts, with room for the
//! binomial noise in the first 23 positions.
//!
//! # What that means for a user
//!
//! An 8-bit checksum catches about **99.6%** of single-word errors. A 12-word
//! phrase has only a 4-bit checksum and catches **93.75%** — one mistake in
//! sixteen sails through. Both are measured below.
//!
//! And the survivors are not harmless. A phrase that passes the checksum with
//! the wrong word decodes to *different entropy*, which is a different wallet:
//! valid addresses, working balance queries, and nothing in it. The checksum is
//! a typo detector, not integrity protection — it fails open, silently, into an
//! empty account. `sweep_survivors_all_decode_to_different_wallets` is the
//! assertion that makes that concrete.

use zavion_crypto::bip39::{Mnemonic, WordCount};
use zavion_crypto::wordlist;

/// Fixed entropy, so the sweep is reproducible. Nothing about the result
/// depends on the value — try another and the fraction lands in the same place.
fn base(count: WordCount) -> Mnemonic {
    let entropy: Vec<u8> = (0..count.entropy_bytes() as u8)
        .map(|i| i.wrapping_mul(97).wrapping_add(13))
        .collect();
    Mnemonic::from_entropy(&entropy).expect("a legal entropy length")
}

/// Substitute every word into every position; return `(attempted, survived)`.
///
/// "Survived" means `from_phrase` accepted it. The original word at each
/// position is skipped — it is not a mutation.
fn sweep(m: &Mnemonic) -> (usize, usize, Vec<Mnemonic>) {
    let phrase = m.phrase();
    let original: Vec<String> = phrase.split(' ').map(str::to_string).collect();

    // One scratch buffer, mutated in place and restored after each position.
    // Rebuilding it 49,152 times would make the test's runtime about the
    // allocator rather than about SHA-256.
    let mut words: Vec<&str> = original.iter().map(String::as_str).collect();

    let mut attempted = 0usize;
    let mut survivors = Vec::new();

    for position in 0..original.len() {
        let kept = words[position];
        for &candidate in wordlist::english() {
            if candidate == kept {
                continue;
            }
            attempted += 1;

            words[position] = candidate;
            if let Ok(mutated) = Mnemonic::from_phrase(&words.join(" ")) {
                survivors.push(mutated);
            }
        }
        words[position] = kept;
    }

    (attempted, survivors.len(), survivors)
}

#[test]
fn checksum_sweep_24_words_catches_about_255_in_256() {
    let m = base(WordCount::W24);
    let (attempted, survived, _) = sweep(&m);

    // 24 positions x 2047 other words.
    assert_eq!(attempted, 24 * 2047);
    assert_eq!(attempted, 49_128);

    let fraction = survived as f64 / attempted as f64;
    println!(
        "24 words: {survived}/{attempted} survived = {:.4}%",
        fraction * 100.0
    );

    // Expected ~191 (see the module docs). The bound is wide enough that the
    // exact entropy chosen above does not matter, and tight enough that an
    // unchecked checksum (49,128 survivors) or an over-strict one (0) fails.
    assert!(
        (100..=320).contains(&survived),
        "survivors {survived} is nowhere near the expected ~191 — the checksum \
         is not doing what the arithmetic says it does"
    );
    assert!((0.002..0.0065).contains(&fraction));
}

#[test]
fn checksum_sweep_last_position_has_exactly_eight_valid_words() {
    // The deterministic half of the explanation. Word 23 carries 3 entropy bits
    // and all 8 checksum bits, so exactly 2^3 of the 2048 words are valid — one
    // per possible entropy tail. Not "about" eight. Exactly eight.
    let m = base(WordCount::W24);
    let phrase = m.phrase();
    let original: Vec<String> = phrase.split(' ').map(str::to_string).collect();

    let mut valid = 0usize;
    for candidate in wordlist::english() {
        let mut words: Vec<&str> = original.iter().map(String::as_str).collect();
        words[23] = candidate;
        if Mnemonic::from_phrase(&words.join(" ")).is_ok() {
            valid += 1;
        }
    }
    assert_eq!(valid, 8, "the last word should have exactly 8 valid values");
}

#[test]
fn checksum_sweep_12_words_catches_only_15_in_16() {
    // The cost of a shorter phrase, measured. A 4-bit checksum lets one
    // single-word typo in sixteen through — 16x worse than 24 words, on top of
    // the 128 fewer bits of entropy.
    let m = base(WordCount::W12);
    let (attempted, survived, _) = sweep(&m);

    assert_eq!(attempted, 12 * 2047);
    let fraction = survived as f64 / attempted as f64;
    println!(
        "12 words: {survived}/{attempted} survived = {:.4}%",
        fraction * 100.0
    );

    // 11 positions x 2047/16 + (last position: 2^7 = 128 valid, 127 others)
    // ~= 1408 + 127 ~= 1535.
    assert!(
        (1250..=1850).contains(&survived),
        "survivors {survived} is nowhere near the expected ~1535"
    );
    // Strictly worse than 24 words, which is the whole point of the comparison.
    assert!(fraction > 0.05, "a 4-bit checksum cannot be this good");
}

#[test]
fn checksum_sweep_survivors_all_decode_to_different_wallets() {
    // The consequence. Every phrase that slipped past the checksum is a *valid*
    // mnemonic — it just is not yours. Same length, same wordlist, real
    // addresses, zero balance, and no error anywhere in the stack to tell the
    // user which of those two things happened.
    let m = base(WordCount::W24);
    let (_, survived, survivors) = sweep(&m);
    assert!(survived > 0, "nothing survived — the sweep did not run");

    let mine = m.to_entropy();
    let my_seed = m.to_seed("");
    for other in &survivors {
        assert_ne!(other, &m);
        assert_ne!(
            *other.to_entropy(),
            *mine,
            "a survivor decoded to my entropy"
        );
        assert_ne!(other.to_seed(""), my_seed);
        // ...and it is fully usable, which is exactly the problem.
        assert_eq!(other.word_count(), WordCount::W24);
        assert!(Mnemonic::from_phrase(&other.phrase()).is_ok());
    }
}
