//! The BIP-39 English wordlist, embedded at compile time.
//!
//! # Why the list is embedded and not loaded
//!
//! This file is not a convenience table. It is **part of the wallet format**.
//! The mapping word ⇄ index is what turns 256 bits of entropy into 24 words and
//! back again, so a wordlist that differs by a single entry produces a different
//! seed from the same phrase — silently, with no error anywhere, and the user
//! discovers it as an empty wallet after a restore.
//!
//! That rules out three things which all look reasonable:
//!
//! | Rejected | What goes wrong |
//! |---|---|
//! | Download at runtime | The network decides what your keys are. Also fails offline, which is exactly when a recovery happens. |
//! | Read from a file next to the binary | Anyone who can write that file can silently redirect every future derivation. |
//! | Depend on a crate that ships it | Better, but a version bump is then able to change the wallet format underneath us. |
//!
//! `include_str!` puts the bytes inside the binary at build time, and
//! [`ENGLISH_SHA256`] pins *which* bytes. Together they mean a wrong wordlist is
//! a failing test rather than a lost wallet.
//!
//! # Why the digest is checked at all
//!
//! Anchoring to a published digest is the same instinct as checking `sha256d`
//! against Bitcoin's genesis merkle root: it replaces "this looks right to me"
//! with agreement against a public record that predates the project. If someone
//! ever re-saves this file with CRLF endings, or an editor appends a newline, or
//! a word gets autocorrected, the digest test fails immediately and names the
//! problem. Without it, every one of those is a silent wallet-format fork.
//!
//! The repo's `.gitattributes` pins `eol=lf` for exactly this reason — on a
//! machine with `core.autocrlf=true` a checkout would otherwise rewrite all 2048
//! lines and change every byte of the digest.
//!
//! # The four properties this module relies on
//!
//! BIP-39 guarantees all four, and [`english()`] is only correct because of
//! them. Each has a test:
//!
//! 1. **Exactly 2048 words** — so an index is exactly 11 bits, with no wasted
//!    space and no unreachable index. This is *why* the packing in `bip39` is
//!    11 bits and not 10 or 12.
//! 2. **Sorted** — so [`index_of`] can binary search instead of scanning, and
//!    lookup cost does not depend on where in the alphabet a word sits.
//! 3. **All distinct** — a duplicate would make word → index ambiguous, which
//!    would make the round trip entropy → phrase → entropy lossy.
//! 4. **First four letters distinct** — this is the property that lets wallets
//!    and hardware devices accept a 4-character abbreviation of each word. It is
//!    a usability guarantee baked into the spec, not an accident of the list.

use std::sync::OnceLock;

use zavion_primitives::Hash256;

use crate::hash::sha256;

/// The raw file, exactly as published with BIP-39.
///
/// One word per line, LF endings, trailing newline. Not public: callers should
/// go through [`english()`] so they cannot accidentally depend on the layout.
const RAW: &str = include_str!("wordlists/english.txt");

/// The number of words in every BIP-39 wordlist.
///
/// `2048 == 2^11`, which is the whole reason a mnemonic word carries exactly
/// 11 bits. Every other size in BIP-39 follows from this one.
pub const COUNT: usize = 2048;

/// Bits of entropy carried by one word. `log2(2048)`.
pub const BITS_PER_WORD: usize = 11;

/// SHA-256 of the official English wordlist file.
///
/// Published alongside the spec in the `bitcoin/bips` repository. This is the
/// value that makes the embedded file *verifiable* rather than merely present.
pub const ENGLISH_SHA256: &str = "2f5eed53a4727b4bf8880d8f3f199efc90e58503646d9ff8eff3a2ed3b24dbda";

/// The parsed wordlist.
///
/// Split once on first use and cached. `OnceLock` rather than a `lazy_static`
/// style dependency because the standard library has covered this since 1.70,
/// and rather than parsing on every call because [`index_of`] runs 24 times per
/// phrase and the sweep test runs it 49,152 times.
static WORDS: OnceLock<[&'static str; COUNT]> = OnceLock::new();

/// The official BIP-39 English wordlist, in spec order.
///
/// The returned slice is sorted, so callers may binary search it directly —
/// though [`index_of`] already does.
///
/// # Panics
///
/// If the embedded file does not contain exactly [`COUNT`] lines. This cannot
/// happen for the file we ship — `wordlist_has_exactly_2048_words` asserts it at
/// test time, and the contents are fixed at compile time, so there is no input
/// that can reach this panic. It fires only if the binary itself was built from
/// a corrupted tree, which is a build-integrity failure and not a runtime error
/// any caller could sensibly handle.
pub fn english() -> &'static [&'static str; COUNT] {
    WORDS.get_or_init(|| {
        let words: Vec<&'static str> = RAW.lines().collect();
        words.try_into().unwrap_or_else(|v: Vec<&'static str>| {
            panic!(
                "embedded BIP-39 wordlist is corrupt: expected {COUNT} words, found {}",
                v.len()
            )
        })
    })
}

/// The word at `index`, or `None` if `index` is out of range.
///
/// Takes `u16` because an 11-bit index cannot exceed 2047 and a `usize` would
/// invite callers to pass something that never came from a mnemonic.
pub fn word(index: u16) -> Option<&'static str> {
    english().get(usize::from(index)).copied()
}

/// The index of `word`, or `None` if it is not in the list.
///
/// Binary search, which is sound **because** the list is sorted — see
/// `wordlist_is_sorted`. If that test ever fails this function silently starts
/// returning `None` for valid words, which is why the property is tested rather
/// than assumed.
///
/// The comparison is exact and case-sensitive: BIP-39 words are lowercase ASCII,
/// and accepting `"Abandon"` here would mean two spellings of one phrase, which
/// is the mnemonic equivalent of a non-canonical encoding.
pub fn index_of(word: &str) -> Option<u16> {
    english()
        .binary_search(&word)
        .ok()
        // Cast is safe: a successful search returns an index < COUNT = 2048.
        .map(|i| i as u16)
}

/// SHA-256 of the embedded wordlist file, as bytes.
///
/// Exposed so a node operator can verify at runtime what was compiled in,
/// without needing the source tree.
pub fn english_digest() -> Hash256 {
    sha256(RAW.as_bytes())
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::collections::HashSet;

    // ---------------------------------------------------------------------
    // The four spec properties. Each of these is load-bearing somewhere else.
    // ---------------------------------------------------------------------

    #[test]
    fn wordlist_has_exactly_2048_words() {
        // Not "about 2048". Exactly. 2047 words would make some 11-bit index
        // unreachable; 2049 would make one unrepresentable.
        assert_eq!(english().len(), COUNT);
        assert_eq!(1usize << BITS_PER_WORD, COUNT);
    }

    #[test]
    fn wordlist_is_sorted() {
        // `index_of` binary searches. Without this property it would return
        // None for perfectly valid words, and a user would be told their
        // correct seed phrase is invalid.
        let words = english();
        assert!(
            words.windows(2).all(|w| w[0] < w[1]),
            "wordlist is not sorted ascending"
        );
    }

    #[test]
    fn wordlist_has_no_duplicates() {
        // A duplicate makes word -> index ambiguous, so entropy -> phrase ->
        // entropy would stop being lossless. Strict sorting above already
        // implies this, but assert it directly: the two properties protect
        // different things and should fail independently.
        let unique: HashSet<&&str> = english().iter().collect();
        assert_eq!(unique.len(), COUNT, "wordlist contains a duplicate word");
    }

    #[test]
    fn first_four_letters_are_unique() {
        // The property that lets hardware wallets accept "aban" for "abandon".
        // Every BIP-39 word is >= 3 chars; the ones with exactly 3 are unique
        // in full, so truncating to 4 is safe for the whole list.
        let mut prefixes: HashSet<&str> = HashSet::with_capacity(COUNT);
        for w in english() {
            let end = w.char_indices().nth(4).map_or(w.len(), |(i, _)| i);
            assert!(
                prefixes.insert(&w[..end]),
                "prefix `{}` (from `{w}`) is not unique",
                &w[..end]
            );
        }
        assert_eq!(prefixes.len(), COUNT);
    }

    // ---------------------------------------------------------------------
    // Anchoring to the published record.
    // ---------------------------------------------------------------------

    #[test]
    fn wordlist_matches_the_official_digest() {
        // Differential testing against a public artifact that predates this
        // project. If this fails, do not "update the constant" — find out what
        // changed the file. The digest is the spec's opinion, not ours.
        assert_eq!(
            english_digest().to_hex(),
            ENGLISH_SHA256,
            "embedded wordlist does not match the digest published with BIP-39"
        );
    }

    #[test]
    fn wordlist_has_no_carriage_returns() {
        // A CRLF checkout on Windows would break the digest test above, but
        // with a confusing message about hashes. This one names the cause.
        // `.gitattributes` pins eol=lf; this asserts the pin actually held.
        assert!(
            !RAW.contains('\r'),
            "wordlist contains CR — line endings were rewritten on checkout"
        );
    }

    #[test]
    fn words_are_lowercase_ascii() {
        // Anything else would mean NFKD normalisation in `bip39` has to do more
        // than lowercase-compare, and would open the door to two spellings of
        // one phrase.
        for w in english() {
            assert!(
                w.chars().all(|c| c.is_ascii_lowercase()),
                "word `{w}` is not lowercase ASCII"
            );
            assert!(w.len() >= 3, "word `{w}` is shorter than 3 characters");
            assert!(w.len() <= 8, "word `{w}` is longer than 8 characters");
        }
    }

    // ---------------------------------------------------------------------
    // The lookup functions, including the cases that should fail.
    // ---------------------------------------------------------------------

    #[test]
    fn known_words_sit_at_known_indices() {
        // Spot checks against the spec's own boundaries.
        assert_eq!(word(0), Some("abandon"));
        assert_eq!(word(2047), Some("zoo"));
        assert_eq!(index_of("abandon"), Some(0));
        assert_eq!(index_of("zoo"), Some(2047));
    }

    #[test]
    fn index_is_out_of_range_past_the_end() {
        assert_eq!(word(2048), None);
        assert_eq!(word(u16::MAX), None);
    }

    #[test]
    fn every_word_round_trips_through_its_index() {
        // The invariant `bip39` will depend on: index -> word -> index is the
        // identity across the entire list, not just at the ends.
        for (i, w) in english().iter().enumerate() {
            let idx = index_of(w).expect("every listed word must be findable");
            assert_eq!(
                usize::from(idx),
                i,
                "`{w}` round-tripped to the wrong index"
            );
            assert_eq!(word(idx), Some(*w));
        }
    }

    #[test]
    fn non_words_are_rejected() {
        // Adversarial: things that are *nearly* words. A lookup that is too
        // permissive here becomes a checksum bypass one layer up.
        for bad in [
            "",          // empty
            " ",         // whitespace
            "abandonn",  // one letter too many
            "abando",    // one letter short
            "Abandon",   // wrong case — must not be silently accepted
            "abandon ",  // trailing space
            " abandon",  // leading space
            "zzzz",      // past the end of the list alphabetically
            "aaaa",      // before the start
            "abandon\n", // the exact failure mode of splitting on the wrong thing
            "aban",      // a valid *prefix*, but not a valid word
        ] {
            assert_eq!(index_of(bad), None, "`{bad}` should not be a valid word");
        }
    }

    #[test]
    fn lookup_is_stable_across_calls() {
        // OnceLock returns the same allocation every time; assert the pointers
        // match so a future refactor cannot quietly start re-parsing per call.
        let a = english();
        let b = english();
        assert!(std::ptr::eq(a, b));
    }
}
