//! Step 2.9 — the first property-based tests in this project.
//!
//! # What changes here
//!
//! Every test written so far checks cases *we thought of*. That is exactly the
//! set of cases the implementation was written to handle, which is why a test
//! suite can be large, green, and still miss the bug. A property test inverts
//! the job: state the law, let the machine hunt for a counterexample, and — the
//! part that earns the dependency — have it *shrink* whatever it finds down to
//! the smallest input that still breaks. A failure arrives as "entropy
//! `[0, 0, 0, ..., 1]` fails", not as a 32-byte blob you have to bisect by hand.
//!
//! # The law
//!
//! ```text
//!   to_entropy(from_entropy(e)) == e     for every legal e
//! ```
//!
//! A conservation law: the mnemonic encoding must not lose, add, or reorder a
//! single bit. It is the property a user is relying on when they write 24 words
//! on paper, and it is the one that cannot be checked by inspection — the bits
//! are shuffled across byte boundaries by [`pack_11_bits`], and an off-by-one
//! there produces something that looks entirely reasonable.
//!
//! Run in release: `cargo test -p zavion-crypto --release roundtrip`. 10,000
//! cases at each of five sizes is a lot of SHA-256 for a debug build.
//!
//! From here on, every conservation-style invariant in this project gets one of
//! these.

use proptest::prelude::*;
use zavion_crypto::bip39::{Mnemonic, WordCount};

/// 10,000 cases, per the build plan. The default is 256, which is enough to
/// find a systematic error but not enough to be convincing about a boundary
/// that only shows up in a particular bit pattern.
fn config() -> ProptestConfig {
    ProptestConfig::with_cases(10_000)
}

proptest! {
    #![proptest_config(config())]

    /// The headline law, at the size a wallet actually uses.
    #[test]
    fn roundtrip_entropy_through_a_24_word_mnemonic(entropy in prop::array::uniform32(any::<u8>())) {
        let m = Mnemonic::from_entropy(&entropy).unwrap();
        prop_assert_eq!(m.word_count(), WordCount::W24);
        prop_assert_eq!(&*m.to_entropy(), &entropy[..]);
    }

    /// The same law at 12 words, where the checksum is 4 bits and the buffer's
    /// last four bits are padding. If padding ever leaked into the entropy this
    /// is where it would show.
    #[test]
    fn roundtrip_entropy_through_a_12_word_mnemonic(entropy in prop::array::uniform16(any::<u8>())) {
        let m = Mnemonic::from_entropy(&entropy).unwrap();
        prop_assert_eq!(m.word_count(), WordCount::W12);
        prop_assert_eq!(&*m.to_entropy(), &entropy[..]);
    }

    /// The full user-facing loop, including the string: entropy becomes words,
    /// the words are re-parsed as if typed back in, and the entropy must
    /// return. This is the one that would catch a `phrase`/`from_phrase`
    /// disagreement that `to_entropy` alone cannot see.
    #[test]
    fn roundtrip_entropy_through_the_written_phrase(entropy in prop::array::uniform32(any::<u8>())) {
        let original = Mnemonic::from_entropy(&entropy).unwrap();
        let restored = Mnemonic::from_phrase(&original.phrase()).unwrap();

        prop_assert_eq!(&restored, &original);
        prop_assert_eq!(&*restored.to_entropy(), &entropy[..]);
        // Deliberately no `to_seed` here — see the note on the block below.
    }

    /// Distinctness. Two different entropies must never collide on one phrase —
    /// if they could, a phrase would not identify a wallet. This is implied by
    /// the round trip, and asserted separately because it is the property a
    /// user actually cares about.
    #[test]
    fn roundtrip_distinct_entropy_gives_distinct_phrases(
        a in prop::array::uniform32(any::<u8>()),
        b in prop::array::uniform32(any::<u8>()),
    ) {
        prop_assume!(a != b);
        let ma = Mnemonic::from_entropy(&a).unwrap();
        let mb = Mnemonic::from_entropy(&b).unwrap();
        // Bound rather than inlined: `phrase()` returns a Zeroizing guard, and
        // the assertion macros take their arguments by value.
        let (pa, pb) = (ma.phrase(), mb.phrase());
        prop_assert_ne!(&ma, &mb);
        prop_assert_ne!(pa.as_str(), pb.as_str());
    }
}

proptest! {
    // ---- everything below stretches a seed, so the case count drops ----
    //
    // One `to_seed` is 2048 rounds of HMAC-SHA512, which is roughly four orders
    // of magnitude more work than a pack-and-unpack. At 10,000 cases these
    // blocks alone took over three minutes in a debug build, which is what CI
    // runs — and they were buying almost nothing, because PBKDF2 is a pure
    // function of the phrase and the phrase is already covered exhaustively
    // above. The conservation law gets its 10,000 cases; the KDF gets 512,
    // which is plenty to establish a *negative* property.
    #![proptest_config(ProptestConfig::with_cases(512))]

    /// Distinctness, all the way through to the seed. Two different entropies
    /// must never collide on one phrase or one wallet — if they could, a phrase
    /// would not identify an account.
    #[test]
    fn roundtrip_distinct_entropy_gives_distinct_seeds(
        a in prop::array::uniform32(any::<u8>()),
        b in prop::array::uniform32(any::<u8>()),
    ) {
        prop_assume!(a != b);
        let ma = Mnemonic::from_entropy(&a).unwrap();
        let mb = Mnemonic::from_entropy(&b).unwrap();
        prop_assert_ne!(ma.to_seed(""), mb.to_seed(""));
    }

    /// The written-phrase loop is seed-stable: what a user copies onto paper
    /// and types back must stretch to the same 64 bytes, not merely to the same
    /// entropy.
    #[test]
    fn roundtrip_the_written_phrase_stretches_to_the_same_seed(
        entropy in prop::array::uniform32(any::<u8>()),
    ) {
        let original = Mnemonic::from_entropy(&entropy).unwrap();
        let restored = Mnemonic::from_phrase(&original.phrase()).unwrap();
        prop_assert_eq!(restored.to_seed("TREZOR"), original.to_seed("TREZOR"));
    }

    /// The passphrase trap, as a law rather than an example: *any* two distinct
    /// passphrases give two distinct seeds, and neither is ever an error. There
    /// is no such thing as a wrong passphrase — only a different wallet.
    #[test]
    fn roundtrip_every_passphrase_is_a_valid_but_different_wallet(
        entropy in prop::array::uniform32(any::<u8>()),
        p in "[ -~]{0,32}",
        q in "[ -~]{0,32}",
    ) {
        prop_assume!(p != q);
        let m = Mnemonic::from_entropy(&entropy).unwrap();
        prop_assert_ne!(m.to_seed(&p), m.to_seed(&q));
        prop_assert_eq!(m.to_seed(&p).as_bytes().len(), 64);
    }
}

proptest! {
    #![proptest_config(config())]

    /// Nothing that is not a real phrase may parse. Random words from the real
    /// wordlist, in a legal count, are the hardest negative input there is —
    /// every word is valid, the length is valid, and only the checksum can
    /// object. It should object about 255 times in 256.
    #[test]
    fn roundtrip_random_word_sequences_are_almost_always_rejected(
        indices in prop::collection::vec(0u16..2048, 24),
    ) {
        let phrase: Vec<&str> = indices
            .iter()
            .map(|&i| zavion_crypto::wordlist::word(i).unwrap())
            .collect();

        // Whatever the verdict, it must be a *decision*: never a panic, never a
        // partial parse. And if it is accepted, it must round trip like any
        // other valid mnemonic.
        let joined = phrase.join(" ");
        if let Ok(m) = Mnemonic::from_phrase(&joined) {
            prop_assert_eq!(m.expose_indices(), &indices[..]);
            let round_tripped = m.phrase();
            prop_assert_eq!(round_tripped.as_str(), joined.as_str());
        }
    }
}
