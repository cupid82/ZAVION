//! BIP-39 mnemonics: entropy you can write on paper.
//!
//! Two layers, and the boundary between them is the point of the module:
//!
//! * [`pack_11_bits`] / [`unpack_11_bits`] — pure bit shuffling between a byte
//!   array and a list of 11-bit word indices. No hashing, no wordlist, no
//!   secrets. Everything else sits on this.
//! * [`Mnemonic`] and [`Seed`] — the wallet-facing types: entropy ⇄ phrase with
//!   the checksum enforced, and the PBKDF2 stretch that turns a phrase into the
//!   64 bytes an HD tree is grown from.
//!
//! # The three values, which are not the same thing
//!
//! Conflating these is the most common BIP-39 misunderstanding, so:
//!
//! | | Size | What it is |
//! |---|---|---|
//! | **Entropy** | 16–32 bytes | The random number. The actual secret. |
//! | **Mnemonic** | 12–24 words | The *same* secret, re-encoded for a human hand, plus a checksum. Reversible. |
//! | **Seed** | 64 bytes | PBKDF2 output. A one-way function of the mnemonic **and a passphrase**. |
//!
//! Entropy ⇄ mnemonic is lossless in both directions. Mnemonic → seed is not:
//! you cannot get a phrase back from a seed, and — the part that surprises
//! people — a single phrase yields a *different* valid seed for every
//! passphrase. See [`Mnemonic::to_seed`].
//!
//! # The problem, stated exactly
//!
//! Entropy is bytes. Words are indices into a 2048-word list, and `2048 == 2^11`,
//! so each word carries exactly 11 bits. 8 and 11 are coprime, so the two grids
//! only line up every 88 bits — meaning **most words straddle a byte boundary**,
//! and the ones that don't are the exception rather than the rule.
//!
//! For a 24-word phrase:
//!
//! ```text
//! 256 bits entropy + 8 bits checksum = 264 bits = 24 x 11   (33 bytes exactly)
//! ```
//!
//! 24 words is the *only* size where the total is a whole number of bytes. The
//! other four sizes are not, and pretending otherwise is the first bug:
//!
//! | Words | Entropy bits | Checksum bits | Total bits | Bytes |
//! |---|---|---|---|---|
//! | 12 | 128 | 4 | 132 | 16.5 |
//! | 15 | 160 | 5 | 165 | 20.625 |
//! | 18 | 192 | 6 | 198 | 24.75 |
//! | 21 | 224 | 7 | 231 | 28.875 |
//! | 24 | 256 | 8 | 264 | **33** |
//!
//! That is why [`pack_11_bits`] takes an explicit `word_count` instead of
//! deriving it from the input length. The caller hands over a buffer that is
//! *at least* big enough and says how many words to read out of it; whatever
//! trailing bits are left over are padding and must not influence the result.
//!
//! # The bit order, which is the decision that matters
//!
//! Bits are read **most-significant-first**, treating the whole buffer as one
//! long big-endian bit string. Bit 0 is the top bit of byte 0. The first word is
//! bits 0..11, the second is bits 11..22, and so on.
//!
//! This is not a style preference. An implementation that reads
//! least-significant-bit-first produces perfectly valid-looking 24-word phrases,
//! round-trips them flawlessly against itself, and derives a completely different
//! wallet from every other BIP-39 implementation on earth. It is a silent fork of
//! the wallet format, discovered when a user restores their phrase into a
//! different wallet and finds nothing there. `single_set_bit_lands_in_exactly_one_word`
//! and `packing_is_msb_first_not_lsb_first` exist to catch precisely that.
//!
//! # A worked example, by hand
//!
//! Entropy `0c1e24e5917779d297e14d45f14e1a1a` — a published BIP-39 vector whose
//! phrase begins *"army van defense …"*. The first four bytes are:
//!
//! ```text
//!  byte:      0x0c       0x1e       0x24       0xe5
//!  bits:    00001100   00011110   00100100   11100101
//!  index:   01234567   89.....15  16.....23  24.....31
//! ```
//!
//! Laid end to end and cut every 11 bits:
//!
//! ```text
//!   0000110000 0 | 11110001001 | 00111001011 | ...
//!   \_ bits 0-10 _/ \_ 11-21 _/ \_ 22-32 _/
//! ```
//!
//! * **Word 0** = bits 0..=10 = `00001100000` = 96 → `army`
//! * **Word 1** = bits 11..=21 = `11110001001` = 1929 → `van`
//! * **Word 2** = bits 22..=32 = `00111001011` = 459 → `defense`
//!
//! Notice what happened. Word 0 ended three bits into byte 1. Word 1 spanned
//! bytes 1, 2 *and* touched byte 2's middle. Word 2 needed a bit from byte 4 —
//! it reached across two whole byte boundaries. There is no alignment to lean
//! on; the only safe mental model is one continuous stream of bits.
//!
//! Two ways to write it, both fine:
//!
//! 1. **Bit at a time.** For each of the `word_count * 11` bit positions `i`,
//!    pull `byte[i / 8]`, select bit `i % 8` from the top, and shift it into the
//!    accumulator for word `i / 11`. Slow, obviously correct, and the version to
//!    write first.
//! 2. **Accumulator.** Walk the bytes, shifting each into a wide register and
//!    tracking how many bits are pending; whenever at least 11 are available,
//!    emit the top 11 and drop them. Fewer operations, one more thing to get
//!    wrong (the register must be wide enough — 8 pending bits plus a new byte
//!    is 16, so `u32` and not `u16`).
//!
//! The tests do not care which you pick.

use core::fmt;

use pbkdf2::pbkdf2_hmac;
use rand::rngs::OsRng;
use rand::RngCore;
use sha2::Sha512;
use subtle::ConstantTimeEq;
use unicode_normalization::UnicodeNormalization;
use zeroize::Zeroizing;

use crate::error::{Error, Result};
use crate::hash::sha256;
use crate::wordlist;

/// Bits carried by one mnemonic word. `log2(2048)`.
///
/// Re-stated here rather than imported so this module reads standalone; the
/// wordlist's [`crate::wordlist::BITS_PER_WORD`] must agree, and
/// `bits_per_word_agrees_with_the_wordlist` asserts it.
pub const BITS_PER_WORD: usize = 11;

/// The largest value an 11-bit index can hold.
pub const MAX_INDEX: u16 = 2047;

/// Packs the first `word_count * 11` bits of `bytes` into 11-bit word indices.
///
/// `bytes` is read as one continuous big-endian bit string: bit 0 is the
/// most-significant bit of `bytes[0]`. Any bits after the first
/// `word_count * 11` are padding and are ignored — see
/// `trailing_bits_beyond_the_last_word_are_ignored`.
///
/// In BIP-39 terms, `bytes` is the entropy with the checksum byte appended, and
/// `word_count` is the phrase length. For a 12-word phrase that means a 17-byte
/// buffer of which only 132 bits are read; for 24 words, 33 bytes of which all
/// 264 are read.
///
/// Every returned index is `<= `[`MAX_INDEX`], because 11 bits cannot express
/// more — that is a property of the output type's construction, not a check.
///
/// # Errors
///
/// [`Error::NotEnoughBits`] if `bytes` is too short to supply
/// `word_count * 11` bits. Check this **before allocating** the output vector:
/// `word_count` is the allocation size, and validating it first is the same
/// discipline every length prefix in this codebase gets.
///
/// # Examples
///
/// ```
/// use zavion_crypto::bip39::pack_11_bits;
///
/// // The worked example from this module's docs.
/// let entropy = [0x0c, 0x1e, 0x24, 0xe5, 0x91];
/// assert_eq!(pack_11_bits(&entropy, 3).unwrap(), vec![96, 1929, 459]);
/// ```
pub fn pack_11_bits(bytes: &[u8], word_count: usize) -> Result<Vec<u16>> {
    // The budget check comes first, and it is deliberately *before* the
    // allocation below. `word_count` arrives from a phrase length, which on the
    // wallet-restore path is whatever a user (or a file, or a QR code) said it
    // was; `Vec::with_capacity` on an unvalidated count is the same one-packet
    // OOM the codec's length prefixes are guarded against.
    //
    // `saturating_mul` rather than `*`: `usize::MAX / 16 * 11` does not wrap,
    // but a caller is free to pass `usize::MAX` itself, and a wrapped product
    // would compare *smaller* than `have` and sail straight through the check.
    let need = word_count.saturating_mul(BITS_PER_WORD);
    let have = bytes.len().saturating_mul(8);
    if need > have {
        return Err(Error::NotEnoughBits {
            need,
            have,
            words: word_count,
        });
    }

    let mut words = Vec::with_capacity(word_count);

    // The accumulator form. `acc` holds the `pending` bits of the stream that
    // have been read out of `bytes` but not yet spent on a word, right-aligned.
    //
    // Width matters: `pending` is at most 10 before a byte is shifted in (11
    // would already have been emitted), so the peak is 10 + 8 = 18 bits. A
    // `u16` silently drops the top two of those and produces plausible,
    // self-consistent, wrong words — which is exactly the failure this module's
    // docs warn about, so the type is `u32`.
    let mut acc: u32 = 0;
    let mut pending: usize = 0;

    for &byte in bytes {
        // Stop at the bit budget, not at the end of the buffer. Everything past
        // `word_count * 11` bits is padding and must not be observable —
        // `trailing_bits_beyond_the_last_word_are_ignored` is the test.
        if words.len() == word_count {
            break;
        }

        acc = (acc << 8) | u32::from(byte);
        pending += 8;

        while pending >= BITS_PER_WORD {
            pending -= BITS_PER_WORD;
            // Most-significant-first: the oldest bits in the accumulator sit at
            // the top, so the next word is the 11 bits *above* the remainder.
            words.push(((acc >> pending) & 0x7ff) as u16);
            // Drop what was just spent, so `acc` never holds more than
            // `pending` meaningful bits and the width argument above holds.
            acc &= (1u32 << pending) - 1;

            if words.len() == word_count {
                break;
            }
        }
    }

    Ok(words)
}

/// Unpacks 11-bit word indices back into bytes.
///
/// The inverse of [`pack_11_bits`]. Produces `ceil(indices.len() * 11 / 8)`
/// bytes: the bits are written most-significant-first, and the final byte is
/// zero-padded on the right when the total is not a whole number of bytes.
///
/// That zero padding is the one place the two functions are not symmetric, and
/// it is worth being deliberate about. `pack` *ignores* trailing bits; `unpack`
/// *invents* them as zero. So `pack(unpack(w)) == w` always holds, while
/// `unpack(pack(b)) == b` holds only when `b`'s trailing bits were already zero.
/// Both directions are tested.
///
/// # Errors
///
/// [`Error::WordIndexOutOfRange`] if any index exceeds [`MAX_INDEX`], naming the
/// position. An index of 2048 or more cannot have come from a real word, so
/// accepting it would silently discard its high bits and hand back entropy that
/// nothing can reproduce.
pub fn unpack_11_bits(indices: &[u16]) -> Result<Vec<u8>> {
    // Validate the whole input before emitting a single byte. Rejecting lazily
    // — mid-stream, as each index is consumed — would hand back a partially
    // built buffer's worth of work and, more importantly, would report whichever
    // bad index the loop happened to reach rather than the first one. A user
    // fixing a phrase wants to be pointed at the earliest wrong word.
    for (position, &index) in indices.iter().enumerate() {
        if index > MAX_INDEX {
            return Err(Error::WordIndexOutOfRange { position, index });
        }
    }

    let total_bits = indices.len() * BITS_PER_WORD;
    let mut bytes = Vec::with_capacity(total_bits.div_ceil(8));

    // Mirror image of `pack_11_bits`: 11 bits in, 8 bits out. Peak `pending` is
    // 7 + 11 = 18, so `u32` again.
    let mut acc: u32 = 0;
    let mut pending: usize = 0;

    for &index in indices {
        acc = (acc << BITS_PER_WORD) | u32::from(index);
        pending += BITS_PER_WORD;

        while pending >= 8 {
            pending -= 8;
            bytes.push(((acc >> pending) & 0xff) as u8);
            acc &= (1u32 << pending) - 1;
        }
    }

    // The asymmetry, and the only place this function invents information: when
    // the bit total is not a whole number of bytes the leftovers are pushed to
    // the *top* of a final byte and the rest is zero. Padding on the left
    // instead would shift every bit of the last word and break the round trip.
    if pending > 0 {
        bytes.push((acc << (8 - pending)) as u8);
    }

    Ok(bytes)
}

// ===========================================================================
// Sizes
// ===========================================================================

/// Length of a BIP-39 seed, in bytes. 512 bits, the output width of SHA-512.
pub const SEED_LEN: usize = 64;

/// PBKDF2 iterations, fixed by BIP-39.
///
/// 2048 is *weak* by 2026 standards — a modern password KDF wants Argon2id and
/// a memory cost, which is exactly what [`crate::keystore`] uses. It is used
/// here anyway, unchanged, because it is the number in the spec, and a seed
/// derived with a different count is unreadable by every other wallet on earth.
/// A "more secure" wallet nobody can restore from is not more secure.
///
/// It matters less than it looks. The stretch protects the *passphrase*, which
/// may be human-chosen and low-entropy. The mnemonic itself already carries
/// 128–256 bits, and no iteration count meaningfully improves on that.
pub const PBKDF2_ROUNDS: u32 = 2048;

/// The literal BIP-39 prepends to the passphrase to form the PBKDF2 salt.
///
/// So an empty passphrase gives the salt `"mnemonic"`, not the empty string —
/// which is why "no passphrase" is still domain-separated from any other
/// PBKDF2 use of the same phrase.
const SALT_PREFIX: &str = "mnemonic";

/// The five mnemonic lengths BIP-39 defines.
///
/// Nothing else is legal, and this enum is why: a bare `usize` word count would
/// let a caller ask for 13 words, and every layer below would have to re-check
/// it. Making the illegal states unrepresentable moves that check to exactly one
/// place — [`WordCount::from_words`].
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub enum WordCount {
    /// 12 words · 128 bits of entropy · 4 checksum bits.
    W12,
    /// 15 words · 160 bits of entropy · 5 checksum bits.
    W15,
    /// 18 words · 192 bits of entropy · 6 checksum bits.
    W18,
    /// 21 words · 224 bits of entropy · 7 checksum bits.
    W21,
    /// 24 words · 256 bits of entropy · 8 checksum bits. The default.
    W24,
}

impl WordCount {
    /// Every legal size, ascending. Used by tests that must cover all five.
    pub const ALL: [WordCount; 5] = [Self::W12, Self::W15, Self::W18, Self::W21, Self::W24];

    /// Number of words in the phrase.
    pub const fn words(self) -> usize {
        match self {
            Self::W12 => 12,
            Self::W15 => 15,
            Self::W18 => 18,
            Self::W21 => 21,
            Self::W24 => 24,
        }
    }

    /// Number of entropy bytes behind the phrase.
    pub const fn entropy_bytes(self) -> usize {
        match self {
            Self::W12 => 16,
            Self::W15 => 20,
            Self::W18 => 24,
            Self::W21 => 28,
            Self::W24 => 32,
        }
    }

    /// Number of entropy bits behind the phrase.
    pub const fn entropy_bits(self) -> usize {
        self.entropy_bytes() * 8
    }

    /// Checksum bits appended to the entropy: `entropy_bits / 32`.
    ///
    /// The ratio is the spec's, and it is what makes the arithmetic close:
    /// `entropy_bits + entropy_bits/32 == words * 11` for all five sizes, and
    /// for no other size. `every_bip39_size_needs_the_buffer_the_table_says`
    /// asserts it rather than trusting it.
    pub const fn checksum_bits(self) -> usize {
        self.entropy_bits() / 32
    }

    /// Bytes needed by [`pack_11_bits`]: the entropy plus one checksum byte.
    ///
    /// One byte covers every size, because the largest checksum is 8 bits.
    pub const fn buffer_bytes(self) -> usize {
        self.entropy_bytes() + 1
    }

    /// The size with this many words.
    ///
    /// # Errors
    ///
    /// [`Error::UnsupportedWordCount`] for anything else — including 0, and
    /// including counts that are multiples of 3 but out of range, like 27.
    pub fn from_words(words: usize) -> Result<Self> {
        Self::ALL
            .into_iter()
            .find(|c| c.words() == words)
            .ok_or(Error::UnsupportedWordCount { words })
    }

    /// The size for this many entropy bytes.
    ///
    /// # Errors
    ///
    /// [`Error::UnsupportedEntropyLength`] for anything but 16, 20, 24, 28, 32.
    /// Note that 15 bytes is refused rather than padded: silently padding would
    /// turn a truncated read into a valid-looking wallet with 8 known bits.
    pub fn from_entropy_len(bytes: usize) -> Result<Self> {
        Self::ALL
            .into_iter()
            .find(|c| c.entropy_bytes() == bytes)
            .ok_or(Error::UnsupportedEntropyLength { bytes })
    }
}

/// The first byte of `SHA-256(entropy)`.
///
/// Only the top [`WordCount::checksum_bits`] of it are used, and that is never
/// more than 8, so one byte is always enough.
///
/// # Why a checksum at all
///
/// It is not integrity protection against an attacker — an attacker who can
/// change your phrase can recompute the checksum. It is protection against
/// *you*: a mistyped or transposed word fails immediately instead of silently
/// opening a different, empty wallet. See the sweep in `tests/checksum_sweep.rs`
/// for how much protection that actually buys.
fn checksum_byte(entropy: &[u8]) -> u8 {
    sha256(entropy).to_bytes()[0]
}

// ===========================================================================
// Mnemonic
// ===========================================================================

/// A BIP-39 mnemonic phrase — entropy in a form a human can copy onto paper.
///
/// # Handling
///
/// This is secret material with the same value as a private key: anyone holding
/// the phrase holds every account derived from it, forever, with no revocation.
/// The type is built accordingly.
///
/// * The words are stored as indices in a [`Zeroizing`] buffer, wiped on drop.
/// * [`Debug`] and [`Display`](fmt::Display) print `Mnemonic(REDACTED)`, so a
///   stray `dbg!`, a `#[derive(Debug)]` on some enclosing struct, or a
///   `tracing::info!("{state:?}")` cannot leak it. This is the single most
///   likely way a seed phrase escapes a real wallet, and it is a *derive macro*
///   away by default — which is why `Debug` here is hand-written.
/// * Getting the words out requires calling [`phrase`](Self::phrase) or
///   [`expose_indices`](Self::expose_indices) by name. That does not make
///   exposure safe; it makes it deliberate, and greppable.
///
/// None of this defends against a debugger attached to a live process, a core
/// dump, or a page swapped to disk before it was wiped. It defends against the
/// accident, which is what actually happens.
#[derive(Clone)]
pub struct Mnemonic {
    /// One 11-bit wordlist index per word. Every entry is `<= `[`MAX_INDEX`].
    indices: Zeroizing<Vec<u16>>,
    /// Cached so every accessor is total rather than fallible. Always equal to
    /// `WordCount::from_words(indices.len()).unwrap()`.
    count: WordCount,
}

impl Mnemonic {
    /// Generate a fresh mnemonic from the operating system's CSPRNG.
    ///
    /// # Why `OsRng` and nothing else
    ///
    /// `OsRng` reads `BCryptGenRandom` on Windows and `getrandom(2)` on Linux —
    /// the kernel's entropy pool, seeded from hardware sources this process
    /// cannot see, observe, or replay.
    ///
    /// Every alternative is a documented way to lose money:
    ///
    /// * **Seeded from the clock.** A wallet created "some time in 2026" has at
    ///   most ~31 million plausible second-resolution seeds. That is a search
    ///   an attacker finishes over a coffee. This is not hypothetical —
    ///   Blockchain.info's 2015 R-value bug and the 2018 "brainwallet" sweeps
    ///   both came down to a search space small enough to enumerate.
    /// * **`thread_rng`.** A userspace ChaCha CSPRNG, fine for simulation, and
    ///   its state lives in this process's heap where any read primitive gets
    ///   it. Kernel entropy does not.
    /// * **Any PRNG you can reproduce.** If you can regenerate the phrase from
    ///   a seed value, so can whoever learns that value.
    ///
    /// The failure is silent and permanent. A weak RNG produces a phrase that
    /// passes every test in this file, encodes correctly, checksums correctly,
    /// and restores correctly. It is indistinguishable from a good one until
    /// the coins are gone.
    pub fn generate(count: WordCount) -> Self {
        let mut entropy = Zeroizing::new(vec![0u8; count.entropy_bytes()]);
        OsRng.fill_bytes(&mut entropy[..]);
        // Infallible: `entropy_bytes()` returns one of the five legal lengths
        // by construction, so `from_entropy` cannot reject it.
        Self::from_entropy(&entropy).expect("entropy_bytes() is always a legal entropy length")
    }

    /// Encode entropy as a mnemonic.
    ///
    /// `entropy` must be 16, 20, 24, 28 or 32 bytes. The checksum is the top
    /// `entropy_bits / 32` bits of `SHA-256(entropy)`, appended before packing.
    ///
    /// # Errors
    ///
    /// [`Error::UnsupportedEntropyLength`] if the length is not one of the five.
    ///
    /// # Examples
    ///
    /// ```
    /// use zavion_crypto::bip39::Mnemonic;
    ///
    /// let m = Mnemonic::from_entropy(&[0u8; 16]).unwrap();
    /// assert!(m.phrase().starts_with("abandon abandon"));
    /// assert!(m.phrase().ends_with("about"));
    /// ```
    pub fn from_entropy(entropy: &[u8]) -> Result<Self> {
        let count = WordCount::from_entropy_len(entropy.len())?;

        // entropy || checksum_byte, as one buffer. `pack_11_bits` reads exactly
        // `words * 11` bits of it and ignores the rest, which is how the four
        // sizes whose checksum is under 8 bits work without special-casing.
        let mut buf = Zeroizing::new(Vec::with_capacity(count.buffer_bytes()));
        buf.extend_from_slice(entropy);
        buf.push(checksum_byte(entropy));

        Ok(Mnemonic {
            indices: Zeroizing::new(pack_11_bits(&buf, count.words())?),
            count,
        })
    }

    /// Parse and fully validate a mnemonic phrase.
    ///
    /// Three things are checked, in this order, and all three must hold:
    ///
    /// 1. The word count is one of the five legal sizes.
    /// 2. Every word is in the BIP-39 English wordlist.
    /// 3. The checksum recomputed from the entropy matches the one the phrase
    ///    carries.
    ///
    /// # Normalisation, and what is deliberately tolerated
    ///
    /// The input is NFKD-normalised **before anything looks at it**, per the
    /// spec. For an English phrase that is a no-op — every word is lowercase
    /// ASCII — but it must happen anyway, because it is what makes a phrase
    /// pasted out of a word processor that composed its characters differently
    /// still parse.
    ///
    /// Splitting is on any run of whitespace, so a double space, a tab, or a
    /// trailing newline from a text file is accepted. That leniency is
    /// deliberate and it is *safe*, because it does not survive: the parsed
    /// words are re-joined with single spaces, and
    /// [`to_seed`](Self::to_seed) derives from that canonical form and never
    /// from the string the caller passed. So the sloppy input and the clean
    /// input give the same wallet, rather than two.
    ///
    /// Case is **not** tolerated. `"Abandon"` is rejected. Lowercasing here
    /// would be a second spelling of one phrase, and the moment two spellings
    /// exist someone will store one and derive from the other.
    ///
    /// # Errors
    ///
    /// [`Error::UnsupportedWordCount`], [`Error::UnknownWord`] (carrying the
    /// position and **never** the word), or [`Error::ChecksumMismatch`].
    pub fn from_phrase(phrase: &str) -> Result<Self> {
        // NFKD first. Doing this after splitting would be a subtle bug: a
        // normalisation form can, in principle, change how a string tokenises.
        let normalized: Zeroizing<String> = Zeroizing::new(phrase.nfkd().collect());

        let words: Vec<&str> = normalized.split_whitespace().collect();
        let count = WordCount::from_words(words.len())?;

        let mut indices = Zeroizing::new(Vec::with_capacity(count.words()));
        for (position, word) in words.iter().enumerate() {
            indices.push(wordlist::index_of(word).ok_or(Error::UnknownWord { position })?);
        }

        // Recover entropy || checksum. Infallible: every index just came out of
        // the wordlist, so none can exceed MAX_INDEX.
        let bytes = Zeroizing::new(unpack_11_bits(&indices)?);
        let (entropy, tail) = bytes.split_at(count.entropy_bytes());

        // Only the top `checksum_bits` of the trailing byte came from the
        // phrase; `unpack_11_bits` zero-padded the rest. Comparing the whole
        // byte would reject every size except 24 words — and comparing nothing
        // would accept every typo. Mask to exactly the bits the phrase encodes.
        let mask = 0xffu8 << (8 - count.checksum_bits());
        if tail[0] != checksum_byte(entropy) & mask {
            return Err(Error::ChecksumMismatch);
        }

        Ok(Mnemonic { indices, count })
    }

    /// The size of this phrase.
    pub fn word_count(&self) -> WordCount {
        self.count
    }

    /// The phrase, as canonical space-separated lowercase words.
    ///
    /// This is the string BIP-39 feeds to PBKDF2, and the string to show a user
    /// when they write their backup down. It is **secret**: the returned
    /// [`Zeroizing`] wipes on drop, so bind it to a variable rather than
    /// cloning it into a longer-lived `String`.
    pub fn phrase(&self) -> Zeroizing<String> {
        // 8 is the longest BIP-39 word, plus one separator.
        let mut out = String::with_capacity(self.count.words() * 9);
        for (i, &index) in self.indices.iter().enumerate() {
            if i > 0 {
                out.push(' ');
            }
            // Infallible: an index in this struct is 11-bit by construction and
            // the wordlist has all 2048.
            out.push_str(wordlist::word(index).expect("index is 11-bit by construction"));
        }
        Zeroizing::new(out)
    }

    /// The raw wordlist indices.
    ///
    /// Named `expose_` for the same reason as
    /// [`SecretKey::expose_seed`](crate::SecretKey::expose_seed): this hands out
    /// the secret, and the call site should say so.
    pub fn expose_indices(&self) -> &[u16] {
        &self.indices
    }

    /// The entropy this phrase encodes, without the checksum.
    ///
    /// Exact inverse of [`from_entropy`](Self::from_entropy) — the round trip is
    /// the property `roundtrip.rs` proves over 10,000 random values.
    pub fn to_entropy(&self) -> Zeroizing<Vec<u8>> {
        // Infallible for the same reason as in `phrase`.
        let mut bytes = Zeroizing::new(
            unpack_11_bits(&self.indices).expect("indices are 11-bit by construction"),
        );
        // Drop the trailing checksum byte (and, for the four non-aligned sizes,
        // the zero padding sharing it).
        bytes.truncate(self.count.entropy_bytes());
        bytes
    }

    /// Stretch the phrase into a 64-byte seed.
    ///
    /// `PBKDF2-HMAC-SHA512(NFKD(phrase), "mnemonic" + NFKD(passphrase), 2048)`.
    ///
    /// # There is no such thing as a wrong passphrase
    ///
    /// This is the trap, and it is worth reading twice. The passphrase is not
    /// checked against anything, because there is nothing to check it against —
    /// it is *salt*, mixed into a KDF whose output is 64 bytes of noise no
    /// matter what goes in.
    ///
    /// So a typo in a passphrase does not produce an error. It produces a
    /// **different, perfectly valid wallet**: correct-looking addresses, a
    /// working balance query, and a balance of zero. The user sees "my funds
    /// are gone", not "wrong password". There is no recovery path other than
    /// remembering the exact original string, byte for byte.
    ///
    /// That cuts both ways, which is the actual point of the feature:
    ///
    /// * It is **plausible deniability**. The phrase with no passphrase opens a
    ///   real wallet holding a small amount. Under coercion, that is the wallet
    ///   you surrender, and nothing in the phrase reveals another exists.
    /// * It is a **25th word**. Someone who photographs your paper backup still
    ///   does not have your keys.
    ///
    /// `two_passphrases_give_two_different_valid_wallets` asserts the property,
    /// and the official vectors pin the exact derivation with the passphrase
    /// `"TREZOR"`.
    ///
    /// # Examples
    ///
    /// ```
    /// use zavion_crypto::bip39::Mnemonic;
    ///
    /// let m = Mnemonic::from_entropy(&[0u8; 32]).unwrap();
    /// // Same phrase, two passphrases, two unrelated wallets. Neither errors.
    /// assert_ne!(m.to_seed(""), m.to_seed("typo"));
    /// ```
    pub fn to_seed(&self, passphrase: &str) -> Seed {
        // The canonical phrase, not the caller's original string — see the
        // normalisation note on `from_phrase`.
        let phrase = self.phrase();

        let mut salt = Zeroizing::new(String::from(SALT_PREFIX));
        salt.extend(passphrase.nfkd());

        let mut out = Zeroizing::new([0u8; SEED_LEN]);
        pbkdf2_hmac::<Sha512>(
            phrase.as_bytes(),
            salt.as_bytes(),
            PBKDF2_ROUNDS,
            &mut out[..],
        );
        Seed(out)
    }
}

/// Constant-time, and length-independent in the sense that matters.
///
/// Word counts are public (a phrase's length is visible on the page), so an
/// early return on differing lengths leaks nothing. The *contents* comparison
/// does not short-circuit: it ORs every difference together and checks once, so
/// the time taken does not reveal how many leading words two phrases share.
/// A naive `==` on the `Vec` would leak exactly that, one word at a time.
impl PartialEq for Mnemonic {
    fn eq(&self, other: &Self) -> bool {
        if self.count != other.count {
            return false;
        }
        let mut diff: u16 = 0;
        for (a, b) in self.indices.iter().zip(other.indices.iter()) {
            diff |= a ^ b;
        }
        diff == 0
    }
}

impl Eq for Mnemonic {}

impl fmt::Debug for Mnemonic {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        // The word count is not secret and is genuinely useful when debugging a
        // length mismatch. The words are.
        write!(f, "Mnemonic({} words, REDACTED)", self.count.words())
    }
}

impl fmt::Display for Mnemonic {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        // Deliberately identical to `Debug`. A `Display` that printed the
        // phrase would mean `println!("{m}")` leaks it, and `println!("{m}")`
        // is what someone writes at 2am while debugging.
        write!(f, "Mnemonic({} words, REDACTED)", self.count.words())
    }
}

// ===========================================================================
// Seed
// ===========================================================================

/// A 64-byte BIP-39 seed: the root every HD key is derived from.
///
/// Redacted in [`Debug`] and [`Display`](fmt::Display) for the same reason as [`Mnemonic`],
/// and with more urgency: the seed is what an attacker actually needs. A phrase
/// is one step further back, but the seed alone spends every account.
#[derive(Clone)]
pub struct Seed(Zeroizing<[u8; SEED_LEN]>);

impl Seed {
    /// The raw 64 bytes. Phase 3 (SLIP-0010) is the intended caller.
    pub fn as_bytes(&self) -> &[u8; SEED_LEN] {
        &self.0
    }

    /// Lowercase hex, for comparing against published test vectors.
    ///
    /// [`Zeroizing`] because a hex seed in a `String` is a plaintext private
    /// key sitting on the heap until the allocator reuses the page.
    pub fn to_hex(&self) -> Zeroizing<String> {
        Zeroizing::new(hex::encode(self.0.as_slice()))
    }
}

/// Constant-time. Seed comparison is rarer than signature comparison but the
/// reasoning is identical: a byte-at-a-time `==` that returns early turns
/// "guess the seed" from 2^512 work into 64 rounds of 256 guesses.
impl PartialEq for Seed {
    fn eq(&self, other: &Self) -> bool {
        self.0.as_slice().ct_eq(other.0.as_slice()).into()
    }
}

impl Eq for Seed {}

impl fmt::Debug for Seed {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "Seed(REDACTED)")
    }
}

impl fmt::Display for Seed {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "Seed(REDACTED)")
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::error::Error;
    use crate::hash::sha256;
    use crate::wordlist;

    // -----------------------------------------------------------------------
    // Anchors to the published record.
    // -----------------------------------------------------------------------

    /// Entropy and phrase from the official BIP-39 English vectors.
    const VECTOR_ENTROPY: [u8; 16] = [
        0x0c, 0x1e, 0x24, 0xe5, 0x91, 0x77, 0x79, 0xd2, 0x97, 0xe1, 0x4d, 0x45, 0xf1, 0x4e, 0x1a,
        0x1a,
    ];
    const VECTOR_PHRASE: &str =
        "army van defense carry jealous true garbage claim echo media make crunch";

    #[test]
    fn the_worked_example_from_the_module_docs() {
        // If this fails, the explanation above is wrong too. Hand-computed:
        // 00001100000 = 96, 11110001001 = 1929, 00111001011 = 459.
        let packed = pack_11_bits(&VECTOR_ENTROPY, 3).unwrap();
        assert_eq!(packed, vec![96, 1929, 459]);
        assert_eq!(wordlist::word(packed[0]), Some("army"));
        assert_eq!(wordlist::word(packed[1]), Some("van"));
        assert_eq!(wordlist::word(packed[2]), Some("defense"));
    }

    #[test]
    fn the_whole_official_vector_packs_to_the_published_phrase() {
        // Differential testing: the indices are not hardcoded here, they are
        // read back out of the wordlist from a phrase published with the spec.
        // 128 bits entropy -> 4 checksum bits -> 12 words, from a 17-byte buffer
        // whose last 4 bits are padding.
        let mut buf = VECTOR_ENTROPY.to_vec();
        buf.push(sha256(&VECTOR_ENTROPY).to_bytes()[0]);

        let expected: Vec<u16> = VECTOR_PHRASE
            .split(' ')
            .map(|w| wordlist::index_of(w).expect("vector phrase must be real words"))
            .collect();
        assert_eq!(expected.len(), 12);

        assert_eq!(pack_11_bits(&buf, 12).unwrap(), expected);
    }

    // -----------------------------------------------------------------------
    // Bit order. The tests that catch a silent wallet-format fork.
    // -----------------------------------------------------------------------

    #[test]
    fn packing_is_msb_first_not_lsb_first() {
        // The top bit of byte 0 is bit 0 of the stream, so it lands in the
        // *high* bit of word 0: 1 << 10 == 1024.
        assert_eq!(pack_11_bits(&[0b1000_0000, 0, 0], 2).unwrap()[0], 1024);
        // The bottom bit of byte 0 is bit 7, so it lands at 1 << (10 - 7) == 8.
        assert_eq!(pack_11_bits(&[0b0000_0001, 0, 0], 2).unwrap()[0], 8);
        // An LSB-first implementation gets both of these backwards and still
        // round-trips against itself perfectly.
    }

    #[test]
    fn single_set_bit_lands_in_exactly_one_word() {
        // The strongest test here. For all 264 bit positions of a 24-word
        // phrase: set exactly one bit, and assert it shows up in word i/11 at
        // bit position i%11 counting from the top — and that every other word
        // is zero. Off-by-one shifts, byte-order mistakes, and boundary bugs
        // all fail this, and it says exactly which bit broke.
        const TOTAL_BITS: usize = 24 * BITS_PER_WORD; // 264
        for i in 0..TOTAL_BITS {
            let mut bytes = [0u8; 33];
            bytes[i / 8] = 1 << (7 - (i % 8));

            let words = pack_11_bits(&bytes, 24).unwrap();
            let expected_word = i / BITS_PER_WORD;
            let expected_value = 1u16 << (BITS_PER_WORD - 1 - (i % BITS_PER_WORD));

            for (w, &got) in words.iter().enumerate() {
                let want = if w == expected_word {
                    expected_value
                } else {
                    0
                };
                assert_eq!(got, want, "bit {i}: word {w} should be {want}, got {got}");
            }
        }
    }

    #[test]
    fn a_flipped_bit_changes_exactly_one_word() {
        // Adversarial framing of the same property against a non-zero buffer:
        // no bit may leak into a neighbouring word. This is what makes a
        // one-word typo detectable rather than a silent re-derivation.
        let base: Vec<u8> = (0..33u8)
            .map(|i| i.wrapping_mul(37).wrapping_add(11))
            .collect();
        let original = pack_11_bits(&base, 24).unwrap();

        for i in 0..24 * BITS_PER_WORD {
            let mut mutated = base.clone();
            mutated[i / 8] ^= 1 << (7 - (i % 8));
            let words = pack_11_bits(&mutated, 24).unwrap();

            let differing: Vec<usize> = (0..24).filter(|&w| words[w] != original[w]).collect();
            assert_eq!(differing, vec![i / BITS_PER_WORD], "bit {i} leaked");
        }
    }

    // -----------------------------------------------------------------------
    // Sizes, boundaries, and padding.
    // -----------------------------------------------------------------------

    /// (word count, entropy bytes, checksum bits, buffer bytes needed).
    const SIZES: [(usize, usize, usize, usize); 5] = [
        (12, 16, 4, 17),
        (15, 20, 5, 21),
        (18, 24, 6, 25),
        (21, 28, 7, 29),
        (24, 32, 8, 33),
    ];

    #[test]
    fn every_bip39_size_needs_the_buffer_the_table_says() {
        for (words, entropy_bytes, checksum_bits, buffer_bytes) in SIZES {
            // The arithmetic the table encodes, asserted rather than trusted.
            assert_eq!(entropy_bytes * 8 / 32, checksum_bits);
            assert_eq!(
                entropy_bytes * 8 + checksum_bits,
                words * BITS_PER_WORD,
                "{words}-word size does not add up"
            );
            assert_eq!(buffer_bytes, entropy_bytes + 1);

            // Exactly enough bytes works; one fewer does not.
            assert!(pack_11_bits(&vec![0u8; buffer_bytes], words).is_ok());
            assert!(pack_11_bits(&vec![0u8; buffer_bytes - 1], words).is_err());

            assert_eq!(
                pack_11_bits(&vec![0u8; buffer_bytes], words).unwrap().len(),
                words
            );
        }
    }

    #[test]
    fn twenty_four_words_is_the_only_size_that_is_whole_bytes() {
        // Stated in the docs; asserted so the docs cannot rot.
        for (words, _, _, _) in SIZES {
            let whole = (words * BITS_PER_WORD) % 8 == 0;
            assert_eq!(whole, words == 24, "{words} words");
        }
    }

    #[test]
    fn trailing_bits_beyond_the_last_word_are_ignored() {
        // A 12-word phrase reads 132 of the buffer's 136 bits. The final 4 bits
        // are padding: changing them must not change a single word. An
        // implementation that reads to the end of the buffer instead of to the
        // bit budget fails here.
        let mut buf = vec![0xa5u8; 17];
        let reference = pack_11_bits(&buf, 12).unwrap();
        for pad in 0..16u8 {
            buf[16] = (buf[16] & 0xf0) | pad;
            assert_eq!(
                pack_11_bits(&buf, 12).unwrap(),
                reference,
                "padding {pad} leaked"
            );
        }
    }

    #[test]
    fn extra_bytes_past_the_requirement_are_ignored() {
        // Over-long input is not an error; it is simply not read. Same buffer,
        // more slack.
        let short = pack_11_bits(&[0xff; 33], 24).unwrap();
        let long = pack_11_bits(&[0xff; 64], 24).unwrap();
        assert_eq!(short, long);
    }

    #[test]
    fn all_zero_and_all_one_bits_hit_both_ends_of_the_range() {
        assert_eq!(pack_11_bits(&[0x00; 33], 24).unwrap(), vec![0u16; 24]);
        assert_eq!(pack_11_bits(&[0xff; 33], 24).unwrap(), vec![MAX_INDEX; 24]);
        // 0xff.. is the reason the output type is u16 and not u8, and the
        // reason no index can ever exceed 2047 by construction.
    }

    #[test]
    fn zero_words_reads_nothing() {
        // Degenerate but reachable through a caller bug; it must not panic and
        // must not touch the buffer.
        assert_eq!(pack_11_bits(&[], 0).unwrap(), Vec::<u16>::new());
        assert_eq!(pack_11_bits(&[0xff; 33], 0).unwrap(), Vec::<u16>::new());
    }

    #[test]
    fn an_empty_buffer_cannot_supply_a_word() {
        assert!(matches!(
            pack_11_bits(&[], 1),
            Err(Error::NotEnoughBits { .. })
        ));
    }

    #[test]
    fn one_bit_short_is_still_an_error() {
        // 33 bytes = 264 bits, exactly 24 words. 32 bytes = 256 bits, which is
        // 8 bits short — enough for 23 words, not 24. The check is on bits, not
        // on a rounded byte count.
        assert!(pack_11_bits(&[0u8; 33], 24).is_ok());
        assert!(pack_11_bits(&[0u8; 32], 24).is_err());
        assert!(pack_11_bits(&[0u8; 32], 23).is_ok());
    }

    #[test]
    fn the_error_reports_the_real_shortfall() {
        // An error that says "invalid input" teaches nothing at 3am.
        match pack_11_bits(&[0u8; 16], 12) {
            Err(Error::NotEnoughBits { need, have, words }) => {
                assert_eq!(need, 132);
                assert_eq!(have, 128);
                assert_eq!(words, 12);
            }
            other => panic!("expected NotEnoughBits, got {other:?}"),
        }
    }

    #[test]
    fn a_huge_word_count_errors_and_does_not_allocate() {
        // The length check must come before Vec::with_capacity. If this test
        // aborts the process instead of failing, the allocation happened first.
        assert!(pack_11_bits(&[0u8; 33], usize::MAX / 16).is_err());
    }

    // -----------------------------------------------------------------------
    // The inverse.
    // -----------------------------------------------------------------------

    #[test]
    fn unpacking_reverses_the_worked_example() {
        // 3 words = 33 bits -> 5 bytes, the last 7 bits zero-padded.
        let bytes = unpack_11_bits(&[96, 1929, 459]).unwrap();
        assert_eq!(bytes.len(), 5);
        assert_eq!(&bytes[..4], &[0x0c, 0x1e, 0x24, 0xe5]);
        // Byte 4 held 0x91 = 1001_0001 in the original, but only its top bit
        // was inside the 33-bit budget. The rest must come back as zero.
        assert_eq!(bytes[4], 0b1000_0000);
    }

    #[test]
    fn unpacked_length_is_the_ceiling_of_the_bit_count() {
        for (words, _, _, buffer_bytes) in SIZES {
            let got = unpack_11_bits(&vec![0u16; words]).unwrap();
            assert_eq!(got.len(), (words * BITS_PER_WORD).div_ceil(8));
            assert_eq!(got.len(), buffer_bytes, "{words} words");
        }
        assert_eq!(unpack_11_bits(&[]).unwrap(), Vec::<u8>::new());
    }

    #[test]
    fn unpacking_rejects_an_index_that_cannot_be_a_word() {
        // 2048 needs 12 bits. Silently masking it off would produce entropy
        // that no phrase reproduces, so it must be refused, and the position
        // must be named so a caller can point at the offending word.
        for bad in [2048u16, 4095, 4096, u16::MAX] {
            let mut words = vec![0u16; 24];
            words[7] = bad;
            match unpack_11_bits(&words) {
                Err(Error::WordIndexOutOfRange { position, index }) => {
                    assert_eq!(position, 7);
                    assert_eq!(index, bad);
                }
                other => panic!("index {bad} should be rejected, got {other:?}"),
            }
        }
        // 2047 is the last legal value and must be accepted.
        assert!(unpack_11_bits(&[MAX_INDEX; 24]).is_ok());
    }

    #[test]
    fn the_first_bad_index_is_the_one_reported() {
        let mut words = vec![0u16; 24];
        words[3] = 2048;
        words[9] = 9999;
        match unpack_11_bits(&words) {
            Err(Error::WordIndexOutOfRange { position, .. }) => assert_eq!(position, 3),
            other => panic!("expected position 3, got {other:?}"),
        }
    }

    // -----------------------------------------------------------------------
    // Round trips. The conservation law.
    // -----------------------------------------------------------------------

    #[test]
    fn words_survive_a_round_trip_at_every_size() {
        // pack(unpack(w)) == w unconditionally: no information about a word can
        // be lost, because every bit of every index is inside the budget.
        for (words, _, _, _) in SIZES {
            let indices: Vec<u16> = (0..words).map(|i| ((i * 137 + 11) % 2048) as u16).collect();
            let bytes = unpack_11_bits(&indices).unwrap();
            assert_eq!(
                pack_11_bits(&bytes, words).unwrap(),
                indices,
                "{words} words"
            );
        }
    }

    #[test]
    fn bytes_survive_a_round_trip_when_no_padding_is_involved() {
        // 24 words is byte-aligned, so this direction is exact: 33 bytes in,
        // the same 33 bytes out. This is the property `Mnemonic::from_phrase`
        // will depend on to recover entropy.
        let bytes: Vec<u8> = (0..33u8)
            .map(|i| i.wrapping_mul(91).wrapping_add(7))
            .collect();
        let indices = pack_11_bits(&bytes, 24).unwrap();
        assert_eq!(unpack_11_bits(&indices).unwrap(), bytes);
    }

    #[test]
    fn the_padded_sizes_round_trip_everything_except_the_padding() {
        // The asymmetry, made explicit: for 12 words the last 4 bits of the
        // 17-byte buffer are outside the budget, so they come back zero. Every
        // other bit is preserved exactly.
        for (words, _, _, buffer_bytes) in SIZES {
            let bytes: Vec<u8> = (0..buffer_bytes as u8)
                .map(|i| i.wrapping_mul(53).wrapping_add(29))
                .collect();
            let indices = pack_11_bits(&bytes, words).unwrap();
            let back = unpack_11_bits(&indices).unwrap();

            let used_bits = words * BITS_PER_WORD;
            let whole = used_bits / 8;
            assert_eq!(
                &back[..whole],
                &bytes[..whole],
                "{words} words: body differs"
            );

            if used_bits % 8 != 0 {
                let keep = 0xffu8 << (8 - used_bits % 8);
                assert_eq!(
                    back[whole],
                    bytes[whole] & keep,
                    "{words} words: padding not zeroed"
                );
                assert_eq!(back.len(), whole + 1);
            }
        }
    }

    // -----------------------------------------------------------------------
    // Cross-module consistency.
    // -----------------------------------------------------------------------

    #[test]
    fn bits_per_word_agrees_with_the_wordlist() {
        // Two constants describing one fact. If they ever disagree, every
        // phrase this crate produces is unreadable by every other wallet.
        assert_eq!(BITS_PER_WORD, wordlist::BITS_PER_WORD);
        assert_eq!(1usize << BITS_PER_WORD, wordlist::COUNT);
        assert_eq!(usize::from(MAX_INDEX), wordlist::COUNT - 1);
    }

    #[test]
    fn every_packed_index_names_a_real_word() {
        // The bridge between this module and the wordlist: whatever bits go in,
        // the output is always a valid lookup. Nothing here can produce a
        // dangling index.
        for seed in 0..64u8 {
            let bytes: Vec<u8> = (0..33u8)
                .map(|i| i.wrapping_mul(seed).wrapping_add(seed))
                .collect();
            for index in pack_11_bits(&bytes, 24).unwrap() {
                assert!(wordlist::word(index).is_some(), "index {index} has no word");
            }
        }
    }

    // -----------------------------------------------------------------------
    // WordCount — the arithmetic that makes every other size work.
    // -----------------------------------------------------------------------

    #[test]
    fn every_word_count_is_internally_consistent() {
        for c in WordCount::ALL {
            assert_eq!(c.entropy_bits(), c.entropy_bytes() * 8);
            assert_eq!(c.checksum_bits(), c.entropy_bits() / 32);
            // The equation the whole scheme rests on.
            assert_eq!(
                c.entropy_bits() + c.checksum_bits(),
                c.words() * BITS_PER_WORD
            );
            assert_eq!(c.buffer_bytes(), c.entropy_bytes() + 1);
            // A checksum never needs a second byte.
            assert!(c.checksum_bits() >= 1 && c.checksum_bits() <= 8);
            assert_eq!(WordCount::from_words(c.words()).unwrap(), c);
            assert_eq!(WordCount::from_entropy_len(c.entropy_bytes()).unwrap(), c);
        }
    }

    #[test]
    fn illegal_sizes_are_refused_not_rounded() {
        // 0 and 27 are the interesting ones: 0 is what an empty string parses
        // to, and 27 is a multiple of 3 that "looks" like it should work.
        for bad in [0usize, 1, 11, 13, 14, 16, 23, 25, 27, 48, usize::MAX] {
            assert!(matches!(
                WordCount::from_words(bad),
                Err(Error::UnsupportedWordCount { words }) if words == bad
            ));
        }
        // 15 bytes must not be padded up to 16 — that would be a wallet with 8
        // attacker-known bits and no error anywhere.
        for bad in [0usize, 15, 17, 31, 33, 64] {
            assert!(matches!(
                WordCount::from_entropy_len(bad),
                Err(Error::UnsupportedEntropyLength { bytes }) if bytes == bad
            ));
        }
    }

    // -----------------------------------------------------------------------
    // from_entropy / to_entropy.
    // -----------------------------------------------------------------------

    #[test]
    fn the_official_vector_entropy_produces_the_official_phrase() {
        let m = Mnemonic::from_entropy(&VECTOR_ENTROPY).unwrap();
        assert_eq!(*m.phrase(), VECTOR_PHRASE);
        assert_eq!(m.word_count(), WordCount::W12);
    }

    #[test]
    fn all_zero_entropy_is_the_famous_abandon_phrase() {
        // The most-published BIP-39 vector there is. 16 zero bytes; the last
        // word is "about" and not "abandon" because it carries the checksum.
        let m = Mnemonic::from_entropy(&[0u8; 16]).unwrap();
        assert_eq!(
            *m.phrase(),
            "abandon abandon abandon abandon abandon abandon \
             abandon abandon abandon abandon abandon about"
        );
    }

    #[test]
    fn entropy_round_trips_at_every_size() {
        for c in WordCount::ALL {
            let entropy: Vec<u8> = (0..c.entropy_bytes() as u8)
                .map(|i| i.wrapping_mul(73).wrapping_add(19))
                .collect();
            let m = Mnemonic::from_entropy(&entropy).unwrap();
            assert_eq!(m.word_count(), c);
            assert_eq!(m.expose_indices().len(), c.words());
            assert_eq!(*m.to_entropy(), entropy, "{} words", c.words());
        }
    }

    #[test]
    fn from_entropy_rejects_every_illegal_length() {
        for len in 0..40usize {
            let legal = WordCount::ALL.iter().any(|c| c.entropy_bytes() == len);
            assert_eq!(
                Mnemonic::from_entropy(&vec![0u8; len]).is_ok(),
                legal,
                "{len} bytes"
            );
        }
    }

    #[test]
    fn the_checksum_is_the_top_bits_of_the_entropy_hash() {
        // Recompute the spec's rule independently of the implementation and
        // check the packed words agree. A checksum taken from the *bottom* bits,
        // or from sha256d instead of sha256, passes every round-trip test in
        // this file and fails only here and against the published vectors.
        for c in WordCount::ALL {
            let entropy: Vec<u8> = (0..c.entropy_bytes() as u8).collect();
            let m = Mnemonic::from_entropy(&entropy).unwrap();

            let expected = sha256(&entropy).to_bytes()[0] >> (8 - c.checksum_bits());
            let last = *m.expose_indices().last().unwrap();
            let carried = last & ((1u16 << c.checksum_bits()) - 1);
            assert_eq!(u16::from(expected), carried, "{} words", c.words());
        }
    }

    // -----------------------------------------------------------------------
    // from_phrase: the validation.
    // -----------------------------------------------------------------------

    #[test]
    fn a_valid_phrase_parses_back_to_its_entropy() {
        let m = Mnemonic::from_phrase(VECTOR_PHRASE).unwrap();
        assert_eq!(*m.to_entropy(), VECTOR_ENTROPY);
        assert_eq!(m, Mnemonic::from_entropy(&VECTOR_ENTROPY).unwrap());
    }

    #[test]
    fn a_wrong_word_count_is_rejected() {
        let words: Vec<&str> = VECTOR_PHRASE.split(' ').collect();
        // Truncations. 12 is deliberately absent — that is the valid phrase.
        for take in [0usize, 1, 2, 11] {
            let phrase = words[..take].join(" ");
            assert!(
                matches!(
                    Mnemonic::from_phrase(&phrase),
                    Err(Error::UnsupportedWordCount { words }) if words == take
                ),
                "{take} words was not rejected"
            );
        }
        // 13 words: a valid 12 plus one more.
        let thirteen = format!("{VECTOR_PHRASE} zoo");
        assert!(matches!(
            Mnemonic::from_phrase(&thirteen),
            Err(Error::UnsupportedWordCount { words }) if words == 13
        ));
    }

    #[test]
    fn an_unknown_word_is_rejected_and_the_position_is_named() {
        // Position 4 of 12, replaced with something that is not a BIP-39 word.
        // Note `banana` would NOT do here — it is in the wordlist, and the
        // failure would be a checksum mismatch instead.
        assert!(wordlist::index_of("notaword").is_none());
        let mut words: Vec<&str> = VECTOR_PHRASE.split(' ').collect();
        words[4] = "notaword";
        match Mnemonic::from_phrase(&words.join(" ")) {
            Err(Error::UnknownWord { position }) => assert_eq!(position, 4),
            other => panic!("expected UnknownWord, got {other:?}"),
        }

        // The *first* bad word is the one reported, not the last one seen.
        let mut two_bad: Vec<&str> = VECTOR_PHRASE.split(' ').collect();
        two_bad[2] = "notaword";
        two_bad[9] = "alsonotaword";
        match Mnemonic::from_phrase(&two_bad.join(" ")) {
            Err(Error::UnknownWord { position }) => assert_eq!(position, 2),
            other => panic!("expected position 2, got {other:?}"),
        }
    }

    #[test]
    fn an_error_never_contains_any_word_of_the_phrase() {
        // The rule from `error.rs`, asserted rather than trusted. Rendering the
        // error must not leak a single word — not the bad one, not its
        // neighbours, and not the phrase it came from.
        let mut words: Vec<&str> = VECTOR_PHRASE.split(' ').collect();
        words[4] = "notaword";
        let rendered = Mnemonic::from_phrase(&words.join(" "))
            .unwrap_err()
            .to_string();
        for w in &words {
            assert!(
                !rendered.contains(w),
                "error message leaked the word `{w}`: {rendered}"
            );
        }

        // Same for a checksum failure, which is the case where every word was
        // individually valid and the whole phrase is therefore known-good input.
        let mut swapped: Vec<&str> = VECTOR_PHRASE.split(' ').collect();
        swapped.swap(0, 1);
        let rendered = Mnemonic::from_phrase(&swapped.join(" "))
            .unwrap_err()
            .to_string();
        for w in &swapped {
            assert!(!rendered.contains(w), "checksum error leaked `{w}`");
        }
    }

    #[test]
    fn case_is_not_silently_accepted() {
        // Two spellings of one phrase is the mnemonic version of a
        // non-canonical encoding: someone stores one and derives from the other.
        for bad in [
            "Army van defense carry jealous true garbage claim echo media make crunch",
            "ARMY VAN DEFENSE CARRY JEALOUS TRUE GARBAGE CLAIM ECHO MEDIA MAKE CRUNCH",
        ] {
            assert!(matches!(
                Mnemonic::from_phrase(bad),
                Err(Error::UnknownWord { position: 0 })
            ));
        }
    }

    #[test]
    fn untidy_whitespace_parses_to_the_same_wallet() {
        // Leniency that cannot fork a wallet: all four spellings canonicalise
        // to one phrase and therefore one seed.
        let canonical = Mnemonic::from_phrase(VECTOR_PHRASE).unwrap();
        for messy in [
            format!("  {VECTOR_PHRASE}  "),
            VECTOR_PHRASE.replace(' ', "  "),
            VECTOR_PHRASE.replace(' ', "\t"),
            format!("{VECTOR_PHRASE}\n"),
        ] {
            let m = Mnemonic::from_phrase(&messy).unwrap();
            assert_eq!(m, canonical);
            assert_eq!(*m.phrase(), VECTOR_PHRASE);
            assert_eq!(m.to_seed(""), canonical.to_seed(""));
        }
    }

    #[test]
    fn a_transposition_fails_the_checksum() {
        // Two valid words in the wrong order. Every word is in the list, so
        // only the checksum can catch this — and it must.
        let mut words: Vec<&str> = VECTOR_PHRASE.split(' ').collect();
        words.swap(3, 7);
        assert!(matches!(
            Mnemonic::from_phrase(&words.join(" ")),
            Err(Error::ChecksumMismatch)
        ));
    }

    #[test]
    fn the_checksum_is_actually_checked_at_every_size() {
        // The bug this catches: comparing the whole trailing byte instead of
        // masking to `checksum_bits` makes every non-24-word phrase fail, and
        // comparing nothing makes every typo pass. Both are caught by requiring
        // that a real phrase passes AND a mutated one does not, at all five
        // sizes.
        for c in WordCount::ALL {
            let entropy: Vec<u8> = (0..c.entropy_bytes() as u8)
                .map(|i| i.wrapping_mul(31).wrapping_add(5))
                .collect();
            let good = Mnemonic::from_entropy(&entropy).unwrap();
            let phrase = good.phrase();
            assert!(
                Mnemonic::from_phrase(&phrase).is_ok(),
                "{} words",
                c.words()
            );

            // Replace the *first* word, which is pure entropy at every size, so
            // the checksum is guaranteed to disagree unless it is unchecked.
            let mut words: Vec<&str> = phrase.split(' ').collect();
            let replacement = if words[0] == "abandon" {
                "zoo"
            } else {
                "abandon"
            };
            words[0] = replacement;
            assert!(
                matches!(
                    Mnemonic::from_phrase(&words.join(" ")),
                    Err(Error::ChecksumMismatch)
                ),
                "{} words: a wrong first word was accepted",
                c.words()
            );
        }
    }

    // -----------------------------------------------------------------------
    // Seeds and passphrases.
    // -----------------------------------------------------------------------

    #[test]
    fn seed_vectors_first_official_entry() {
        // The first official BIP-39 vector, passphrase "TREZOR". The full set
        // is in tests/bip39_vectors.rs; this one is here so the module is not
        // silently broken while the integration tests are filtered out.
        let m = Mnemonic::from_entropy(&[0u8; 16]).unwrap();
        assert_eq!(
            *m.to_seed("TREZOR").to_hex(),
            "c55257c360c07c72029aebc1b53c05ed0362ada38ead3e3e9efa3708e5349553\
             1f09a6987599d18264c1e1c92f2cf141630c7a3c4ab7c81b2f001698e7463b04"
        );
    }

    #[test]
    fn a_seed_is_always_sixty_four_bytes() {
        for c in WordCount::ALL {
            let m = Mnemonic::generate(c);
            assert_eq!(m.to_seed("").as_bytes().len(), SEED_LEN);
            // The seed width does not track the entropy width: 12 words and 24
            // words both stretch to 512 bits. The strength differs; the size
            // does not.
            assert_eq!(m.to_seed("x").as_bytes().len(), 64);
        }
    }

    #[test]
    fn two_passphrases_give_two_different_valid_wallets() {
        // 2.13, the trap: neither of these is an error, and neither is "the
        // right one". A typo silently opens an empty wallet.
        let m = Mnemonic::from_entropy(&VECTOR_ENTROPY).unwrap();
        let a = m.to_seed("correct horse");
        let b = m.to_seed("correct  horse"); // one extra space
        let none = m.to_seed("");

        assert_ne!(a, b);
        assert_ne!(a, none);
        assert_ne!(b, none);
        // All three are structurally valid. Nothing distinguishes them.
        for s in [&a, &b, &none] {
            assert_eq!(s.as_bytes().len(), SEED_LEN);
            assert!(s.as_bytes().iter().any(|&b| b != 0));
        }
    }

    #[test]
    fn the_empty_passphrase_salt_is_the_literal_mnemonic() {
        // Guards the salt construction: `"mnemonic" + passphrase`, not
        // `passphrase` alone and not `"mnemonic" + " " + passphrase`. If the
        // prefix were dropped, this seed would differ from every other wallet's.
        assert_eq!(SALT_PREFIX, "mnemonic");
        let m = Mnemonic::from_entropy(&[0u8; 16]).unwrap();
        let phrase = m.phrase();
        let mut expected = [0u8; SEED_LEN];
        pbkdf2_hmac::<Sha512>(phrase.as_bytes(), b"mnemonic", PBKDF2_ROUNDS, &mut expected);
        assert_eq!(m.to_seed("").as_bytes(), &expected);
    }

    #[test]
    fn passphrases_are_nfkd_normalised() {
        // "é" as one codepoint (U+00E9) and as e + combining acute (U+0065
        // U+0301) are the same passphrase to a human and to NFKD, and two
        // different byte strings to a naive implementation. A wallet that
        // skips this locks users out depending on which keyboard they used.
        let m = Mnemonic::from_entropy(&[7u8; 32]).unwrap();
        assert_eq!(m.to_seed("caf\u{e9}"), m.to_seed("cafe\u{301}"));
        // And it is not simply ignoring the passphrase.
        assert_ne!(m.to_seed("caf\u{e9}"), m.to_seed("cafe"));
    }

    #[test]
    fn the_rounds_and_length_are_the_spec_numbers() {
        // Never change these to make something pass. Both are wallet format.
        assert_eq!(PBKDF2_ROUNDS, 2048);
        assert_eq!(SEED_LEN, 64);
    }

    // -----------------------------------------------------------------------
    // Generation.
    // -----------------------------------------------------------------------

    #[test]
    fn generate_produces_a_valid_phrase_at_every_size() {
        for c in WordCount::ALL {
            let m = Mnemonic::generate(c);
            assert_eq!(m.word_count(), c);
            assert_eq!(m.expose_indices().len(), c.words());
            assert_eq!(m.to_entropy().len(), c.entropy_bytes());
            // The strongest end-to-end claim: whatever it made, it can read back.
            let reparsed = Mnemonic::from_phrase(&m.phrase()).unwrap();
            assert_eq!(reparsed, m);
        }
    }

    #[test]
    fn generated_entropy_is_not_constant() {
        // A weak-RNG canary. It cannot prove the entropy is *good* — nothing in
        // a unit test can — but a stubbed or zeroed RNG fails here immediately.
        let a = Mnemonic::generate(WordCount::W24);
        let b = Mnemonic::generate(WordCount::W24);
        assert_ne!(a, b);
        assert_ne!(*a.to_entropy(), vec![0u8; 32]);
    }

    // -----------------------------------------------------------------------
    // 2.11 — the secret must not be printable by accident.
    // -----------------------------------------------------------------------

    #[test]
    fn redaction_covers_both_debug_and_display() {
        let m = Mnemonic::from_phrase(VECTOR_PHRASE).unwrap();
        let seed = m.to_seed("TREZOR");

        let rendered = format!("{m:?} {m} {seed:?} {seed}");

        for word in VECTOR_PHRASE.split(' ') {
            assert!(rendered.contains("REDACTED"));
            assert!(!rendered.contains(word), "debug output leaked `{word}`");
        }
        // Nor the seed, in hex or in raw bytes.
        assert!(!rendered.contains(&*m.to_seed("TREZOR").to_hex()));
        assert!(!rendered.contains(&hex::encode(VECTOR_ENTROPY)));
    }

    #[test]
    fn redaction_survives_being_nested_in_a_derived_debug() {
        // The realistic leak: nobody prints the mnemonic directly, they print
        // the struct that holds it. `#[derive(Debug)]` on that struct is one
        // line and would publish the phrase if `Mnemonic`'s Debug were derived.
        #[derive(Debug)]
        #[allow(dead_code)]
        struct WalletState {
            label: &'static str,
            mnemonic: Mnemonic,
            seed: Seed,
        }

        let m = Mnemonic::from_phrase(VECTOR_PHRASE).unwrap();
        let state = WalletState {
            label: "hot",
            seed: m.to_seed(""),
            mnemonic: m,
        };
        let rendered = format!("{state:?}");
        assert!(rendered.contains("hot"));
        for word in VECTOR_PHRASE.split(' ') {
            assert!(!rendered.contains(word), "nested debug leaked `{word}`");
        }
    }

    #[test]
    fn equality_does_not_depend_on_how_the_mnemonic_was_built() {
        let a = Mnemonic::from_entropy(&VECTOR_ENTROPY).unwrap();
        let b = Mnemonic::from_phrase(VECTOR_PHRASE).unwrap();
        assert_eq!(a, b);

        // Different sizes are never equal, even if one is a prefix of the other.
        assert_ne!(
            Mnemonic::from_entropy(&[0u8; 16]).unwrap(),
            Mnemonic::from_entropy(&[0u8; 32]).unwrap()
        );
        // And a one-word difference is caught.
        let mut words: Vec<&str> = VECTOR_PHRASE.split(' ').collect();
        words[11] = "crush";
        if let Ok(other) = Mnemonic::from_phrase(&words.join(" ")) {
            assert_ne!(a, other);
        }
    }
}
