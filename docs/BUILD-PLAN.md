# Zavion — The Build Plan

**The step-by-step execution plan for building the Zavion Layer-1 blockchain.**

This is the *doing* document. [`00-MASTER-ROADMAP.md`](00-MASTER-ROADMAP.md) is the
*understanding* document — it explains why every decision was made. This file
turns that into an ordered list of steps small enough to finish in one sitting.

---

## How to use this file

You are a vibe coder. You use Claude Code. You do not (yet) know blockchain
internals. This file is built for exactly that, and it assumes nothing else.

Every step has up to four parts:

| Marker | Meaning |
|---|---|
| **Ask Claude:** | Copy this prompt into Claude Code. It is written to be pasted verbatim. |
| **Verify:** | A command you run yourself. If it does not pass, **do not go to the next step.** |
| **Explain:** | A question you must be able to answer *out loud, without looking at the code*. This is the gate. |
| **Commit:** | Save the work. Commit messages matter — they are your project history. |

### The three rules that make this work

1. **Never move to the next step with a red test.** Not "I'll fix it later."
   Red now is red forever.
2. **Never skip an Explain gate.** If you cannot answer it, ask Claude
   *"explain this to me like I know nothing, then quiz me on it strictly"*
   until you can. This costs 15 minutes and saves the project.
3. **Never change a constant to make a test pass.** In an app that is sloppy.
   In consensus code it means your chain accepts blocks other nodes reject, and
   you find out months later with a permanently forked network.

### Every step ends the same way

```bash
git add -A && git commit -m "M2.3: BIP-39 wordlist embedded (3 tests green)" && git push origin main
```

Commit at **every** green test run. `git commit` is free. It is also the only
thing that makes "break it on purpose" safe — you always have an undo button.

### Step numbering

Steps are `PHASE.STEP`. Step `12.7` is phase 12, step 7. When you come back to
this project after two weeks off, you tell Claude *"we are on step 12.7"* and it
has everything it needs.

---

## Verified baseline — checked by running it, 2026-08-03

Everything below was confirmed on the real repo, not copied from docs.

| | |
|---|---|
| Repo | `D:\zavion` |
| Git | ✅ initialised, `main`, remote `github.com/cupid82/ZAVION.git`, clean tree |
| Toolchain | Rust 1.97.1 x86_64-pc-windows-**gnu**, pinned in `rust-toolchain.toml` ✅ |
| `cargo` on PATH | ❌ **no** — step 0.1 |
| Tests | **180 passed, 2 ignored, 0 failed** (cli 3 · codec 30 · crypto 71 · primitives 76) |
| Code | ~5,776 lines across 4 crates |
| Milestones done | M0 ✅ · M1 ✅ |

Two doc bugs still live, both fixed in Phase 0:
`docs/00-MASTER-ROADMAP.md` line 10 says **177 tests** (it is 180), and it links
`docs/01-ARCHITECTURE.md`, which does not exist.

---

## Phase index

| # | Phase | Milestone | Steps | Est. |
|---:|---|---|---:|---|
| 0 | Ground rules and repo hygiene | — | 12 | 1 day |
| 1 | Prove you own what you already built | M0–M1 gate | 11 | 1 week |
| 2 | Mnemonics — 24 words on paper | M2a | 15 | 4 days |
| 3 | HD derivation and the wallet CLI | M2b | 15 | 4 days |
| 4 | The UTXO lab | M3a | 13 | 1 week |
| 5 | Coin selection, measured | M3b | 12 | 1 week |
| 6 | The transaction and the sighash | M4a | 15 | 5 days |
| 7 | Fees, and your first fuzzer | M4b | 13 | 3 days |
| 8 | Headers, blocks, genesis | M5a | 14 | 4 days |
| 9 | Account state and the chain | M5b | 14 | 4 days |
| 10 | Mining — the chain comes alive ⛏️ | M6a | 14 | 1 week |
| 11 | Difficulty, timestamps, fork choice | M6b | 15 | 1 week |
| 12 | Persistent storage with redb | M7a | 14 | 1 week |
| 13 | Undo logs and crash consistency ⭐ | M7b | 13 | 4 days |
| 14 | The mempool and the fee market | M8 | 16 | 1 week |
| 15 | P2P transport and the Noise handshake | M9a | 15 | 1.5 wk |
| 16 | Peers, gossip, and eclipse defence | M9b | 15 | 1.5 wk |
| 17 | The deterministic simulator ⭐⭐ + sync | M9c/M10a | 14 | 1.5 wk |
| 18 | Reorgs — the chain changes its mind | M10b | 13 | 1 week |
| 19 | JSON-RPC and REST | M11a | 15 | 1 week |
| 20 | WebSockets and the block explorer | M11b | 14 | 1 week |
| 21 | 🏁 Docker testnet, metrics, chaos | M12 | 16 | 1.5 wk |
| 22 | The ZVM — a machine that runs code | M13a | 15 | 2.5 wk |
| 23 | Gas, storage, precompiles, contracts | M13b | 15 | 2.5 wk |
| 24 | A language: lexer, parser, AST | M14a | 14 | 2 wk |
| 25 | Types, IR, codegen, ABI | M14b | 14 | 2 wk |
| 26 | Tokens, SDK, a DApp people can use | M15 | 15 | 2 wk |
| 27 | Proof of Stake and BFT consensus | M16a | 15 | 3 wk |
| 28 | Slashing, finality, governance | M16b | 14 | 3 wk |
| 29 | Light client, bridge, threat model | M17 | 14 | 4 wk |
| 30 | Security hardening | M18a | 14 | 2 wk |
| 31 | Performance | M18b | 12 | 2 wk |
| 32 | Mainnet | M18c | 14 | 2 wk |

**33 phases · 464 steps.**

### The three legitimate finish lines

You do **not** have to do all 33 phases. Three of these are honest places to stop:

| Stop after | You have | What you can truthfully say |
|---|---|---|
| **Phase 11** | Mining, blocks, PoW, correct difficulty | *"I built a working blockchain."* True, and more than most. |
| **Phase 21** 🏁 | A full L1: P2P, sync, reorgs, explorer, 5-node testnet | *"I built and operated a Layer-1 network."* Genuinely rare. |
| **Phase 32** | Everything, including a VM and PoS | *"I am a protocol engineer."* A career, not a project. |

**Aim for Phase 21.** Decide the rest when you get there. Phase 21 is the point
of maximum portfolio value per hour invested.

---
---

# Phase 0 — Ground rules and repo hygiene

**Goal:** remove every source of friction and every stale claim before you write
a line of new code. One day. Do not skip it — every one of these will otherwise
bite you at the worst possible moment.

- [ ] **0.1** Put `cargo` on your PATH permanently.
  **Verify:** run `setx PATH "D:\zavion\.toolchain\extract\Rust\bin;%PATH%"`, open a **brand new** terminal, then `cargo --version` → should print `cargo 1.97.1`.
  Until you do this, every single command needs a full path prefix. It is 30 seconds and you will feel it every session for a year.

- [x] **0.2** Confirm the baseline yourself. Do not trust this document.
  **Verify:** `cargo test --workspace` → **180 passed, 2 ignored, 0 failed**.
  **Explain:** why does a project this small have 180 tests? (Answer: because they are adversarial — every bit flip, every address mutation — not confirmatory.)

- [x] **0.3** Fix the stale test count.
  **Ask Claude:** "In `docs/00-MASTER-ROADMAP.md`, line 10 says 177 tests. The real number is 180 passing and 2 ignored. Fix that line and search the whole repo for any other stale test counts."
  **Verify:** `grep -rn "177" docs/ README.md` returns nothing about tests.

- [x] **0.4** Kill the dead link.
  **Ask Claude:** "`docs/00-MASTER-ROADMAP.md` references `docs/01-ARCHITECTURE.md`, which does not exist. Write it: the crate layout, the dependency graph with arrows, the six-layer model, and the rule that a crate may never depend on anything to its right. Keep it under 200 lines and make every diagram ASCII so it renders on GitHub."
  **Verify:** `ls docs/01-ARCHITECTURE.md` and click the link on GitHub after pushing.

- [x] **0.5** Move your design decisions into the repo.
  **Ask Claude:** "Create `docs/02-DESIGN-DECISIONS.md` with a table of every settled protocol decision — language, ledger model, signatures, hash, merkle shape, money type, serialization, address encoding, database, P2P, consensus, `overflow-checks`, `verify_strict` — each with the alternative we rejected and why. Then a second table of pending decisions with the milestone that forces them."
  **Explain:** why does a portfolio repo need this file more than it needs more code?

- [x] **0.6** Check the ignore rules are actually right.
  **Verify:** `cat .gitignore` — must contain `/target`, `/.toolchain`, `*.log`, and now also `*.json` keystores and `pw.txt`. Then `git status --short` must be empty. A committed private key is unrecoverable — GitHub caches everything.

- [ ] **0.7** Add continuous integration.
  **Ask Claude:** "Add `.github/workflows/ci.yml` that runs on push and PR to main: `cargo fmt --all --check`, `cargo clippy --workspace --all-targets -- -D warnings`, `cargo test --workspace`, and `cargo audit`. Pin the toolchain from `rust-toolchain.toml`. Use the stable ubuntu runner."
  **Verify:** push, then watch the green tick appear on GitHub.

- [x] **0.8** Install the tools you will need later, once.
  **Verify:** `cargo install cargo-audit cargo-fuzz cargo-nextest` then `cargo audit` → should report no known vulnerabilities.

- [x] **0.9** Start a confusion log inside the repo.
  **Ask Claude:** "Create `docs/CONFUSION-LOG.md` with a simple table: Date | What I did not understand | Milestone | Resolved? | Answer in my own words."
  This is the single most useful habit in the whole project. Every time Claude writes something you do not follow and you move on anyway — **that is fine** — but write it down. Undocumented confusion compounds. Documented confusion is just a to-do.

- [x] **0.10** Write down the workflow you will use for the next year.
  **Ask Claude:** "Add a `## Working agreement` section to `CLAUDE.md` at the repo root: (1) never make a protocol decision without stating the trade-off and asking me to confirm, (2) after every feature, write adversarial tests that would catch a subtly wrong version, (3) quiz me strictly at the end of every session, (4) never change a constant to make a test pass."
  **Verify:** `ls CLAUDE.md` — Claude Code reads this automatically every session from now on.

- [ ] **0.11** Set the block reward and emission schedule. **This is a protocol decision — do not let it be decided by default.**
  **Ask Claude:** "Give me three options for Zavion's block reward and emission curve — Bitcoin-style halving, smooth exponential decay, and halving-with-tail-emission. For each: the emission curve to the 100,000,000 ZON cap at 15-second blocks, and what pays for security once the reward approaches zero. Do not pick for me. Give me the trade-offs and let me decide."
  **Explain:** write your choice and *why* into `docs/02-DESIGN-DECISIONS.md` **in your own words**. If you cannot write the trade-off yourself, you have not made a decision — you have accepted a default.

- [x] **0.12** Commit and push.
  **Commit:** `git add -A && git commit -m "Phase 0: CI, docs fixed, design decisions recorded" && git push origin main`

---

# Phase 1 — Prove you own what you already built

**Goal:** M0 and M1 are excellent code. You did not write them. This phase makes
them *yours*. Everything after this depends on the crypto core being correct
**and understood** — the first is already true, the second is this phase.

> **Do not skip this to get to the fun part.** Every hour here saves five in
> Phase 15, where bugs stop being "the test is red" and start being "node 3
> disagrees with node 5 about reality, sometimes, after 40 minutes."

- [ ] **1.1** Answer the M1 quiz **in writing, without opening the code.** All 12 questions. It is in `docs/00-MASTER-ROADMAP.md` Part 8.
  Writing is the point. Thinking "yeah I know that" is not an answer.

- [ ] **1.2** Mark yourself honestly against the answer key.
  **Score 8+/12 to continue.** Below 8 → re-read the M0 and M1 sections of the master roadmap and retake. Moving on with a shaky M1 means every later bug feels like magic instead of a mistake you can find.

- [ ] **1.3** Log every question you got wrong into `docs/CONFUSION-LOG.md`, with what you actually misunderstood — not just the right answer.

- [ ] **1.4** Run every single CLI subcommand at least once.
  **Verify:** `cargo run -p zavion-cli -- demo`, then `target/debug/zavion.exe target 0x1d00ffff`, `amount 10.5` (positional — `--zeps` switches it to raw zep), `hash sha256 --text "hello zavion"`, `hash tags`, `merkle root <h1> <h2> <h3>`, `merkle proof --index 1 <h1> <h2> <h3>`.
  You have not run your own binary if you cannot describe what `demo` prints.

- [ ] **1.5** Break an address on purpose.
  Take the address `demo` prints, change **one character**, feed it back to `zavion key address`. Watch bech32m reject it.
  **Explain:** why is that rejection *mathematically guaranteed* for any single-character error, not just very likely? (The answer is BCH codes over GF(32) — ask Claude to walk you through the polymod if it does not land.)

- [ ] **1.6** Break `verify_strict` on purpose.
  **Ask Claude:** "Temporarily change `verify_strict` to `verify` in `crates/zavion-crypto/src/signature.rs`. Do not fix anything else. Then run the tests and tell me exactly which ones go red and what each one was defending against."
  **Verify:** `cargo test -p zavion-crypto` → red. Then `git checkout .` to put it back.
  **Explain:** why is this a *chain split* and not a bug?

- [ ] **1.7** Break canonical encoding on purpose.
  **Ask Claude:** "Temporarily remove the minimal-encoding check in `crates/zavion-codec/src/varint.rs`. Run the tests, show me which go red, and then show me a concrete two-encodings-one-value example and walk me through how an attacker turns that into a double payment."
  **Verify:** red tests, then `git checkout .`
  **Explain:** what is transaction malleability and what did it have to do with Mt. Gox?

- [ ] **1.8** Draw the crate dependency graph from memory. On paper. Then check it against `docs/01-ARCHITECTURE.md`.
  **Explain:** why can `zavion-consensus` never be allowed to see `zavion-rpc`, and how does the Cargo workspace make that a *compile error* rather than a code review comment somebody forgets to leave?

- [ ] **1.9** Write up M0 and M1 in your own words in `docs/LEARNING-LOG.md` — what you built, what surprised you, what you got wrong. Aim for 500 words of *your* prose, not Claude's.
  This is the highest-leverage two hours of the whole phase. Explaining something in your own words is the only reliable test of understanding, and it doubles as interview prep and portfolio content.

- [ ] **1.10** The interview test. Answer these five out loud, no notes:
  1. What is the coin, the base unit, and why integers and never floats?
  2. Walk me through what happens when a transaction is submitted, end to end.
  3. Why accounts over UTXO?
  4. What is domain separation and what attack does it prevent?
  5. Show me the most dangerous line of code in this repo and tell me why.
  You should manage 1, 2 and 4 now. 3 lands in Phase 5, and 5 in Phase 11.

- [ ] **1.11** Commit and push.
  **Commit:** `git add -A && git commit -m "Phase 1: M0/M1 comprehension gate passed, learning log written" && git push origin main`

---

# Phase 2 — Mnemonics: 24 words on paper

**Milestone M2a.** A human-backuppable wallet. This is the first milestone where
*you* write the important function by hand.

**New concepts:** BIP-39 · entropy · checksums · PBKDF2 key stretching · NFKD
normalisation · the difference between a seed and entropy.

- [ ] **2.1** Read the M2 section of `docs/00-MASTER-ROADMAP.md` end to end before writing anything. 20 minutes.

- [ ] **2.2** Understand the shape before you build it.
  **Ask Claude:** "Explain BIP-39 to someone who knows what a private key is and nothing else. Cover: why 2048 words specifically, why 24 words and not 20, where the checksum comes from, and what PBKDF2 is actually doing. Use a worked example with real numbers. Then quiz me on it strictly — do not give me the answers."

- [ ] **2.3** Embed the wordlist.
  **Ask Claude:** "Create `crates/zavion-crypto/src/wordlists/english.txt` with the official BIP-39 English wordlist, and embed it with `include_str!`. Add tests asserting exactly 2048 words, sorted, all unique, first-4-letters unique across the whole list, and that the SHA-256 of the file matches the official digest published with BIP-39."
  **Verify:** `cargo test -p zavion-crypto wordlist`
  **Explain:** why must the wordlist be embedded and checksummed at build time rather than downloaded?

- [ ] **2.4** ✋ **Write this one yourself.** The 11-bit packing.
  Entropy is a byte array. Words are 11-bit indices. Converting between them is fiddly bit manipulation and it is *exactly* the function your hands should remember.
  **Ask Claude:** "Explain how to pack 264 bits into 24 groups of 11 bits, with a worked example on the first 3 words. Then give me the function signature and the tests — **but do not write the function body.** I am writing it."
  **Verify:** your implementation passes the tests Claude wrote.
  If you get stuck for more than 45 minutes, ask for a hint, not the answer.

- [ ] **2.5** Entropy → mnemonic.
  **Ask Claude:** "Implement `Mnemonic::from_entropy` in `crates/zavion-crypto/src/bip39.rs` using my `pack_11_bits`. Support 12/15/18/21/24 word counts. The checksum is the first `entropy_bits/32` bits of `SHA-256(entropy)`."
  **Verify:** `cargo test -p zavion-crypto bip39`

- [ ] **2.6** Mnemonic → entropy, with the checksum enforced.
  **Ask Claude:** "Implement `Mnemonic::from_phrase` with strict validation: unknown word → error naming the position, wrong word count → error, bad checksum → error. Normalise the input to NFKD before anything else. Never include the phrase itself in an error message."
  **Verify:** `cargo test -p zavion-crypto bip39`
  **Explain:** why does the error message never contain the phrase?

- [ ] **2.7** The official test vectors.
  **Ask Claude:** "Add all official BIP-39 English test vectors from the Trezor `vectors.json` as a test: entropy → mnemonic → seed, all three checked."
  **Verify:** `cargo test -p zavion-crypto bip39_vectors` → all pass.
  This is *differential testing* — anchoring your code to a public record instead of your own opinion. Same instinct as anchoring `sha256d` to Bitcoin's genesis merkle root.

- [ ] **2.8** The adversarial sweep.
  **Ask Claude:** "Write a test that takes a valid 24-word mnemonic and substitutes **every** one of the 2048 words into **every** one of the 24 positions — 49,152 mutations — asserting each is rejected unless it happens to be checksum-valid, and report what fraction survive. Then explain why that fraction is what it is."
  **Verify:** `cargo test -p zavion-crypto --release checksum_sweep`
  **Explain:** roughly 1 in 256 single-word substitutions still passes the checksum. Why 1/256, and what does that mean for a user who typos one word?

- [ ] **2.9** Round-trip property test.
  **Ask Claude:** "Add `proptest` as a dev-dependency and write a property test: for 10,000 random entropy values, `entropy → mnemonic → entropy` returns the original bytes exactly."
  **Verify:** `cargo test -p zavion-crypto --release roundtrip`
  This is your first property-based test. From here on, every conservation-style invariant gets one.

- [ ] **2.10** Mnemonic → seed.
  **Ask Claude:** "Implement `Mnemonic::to_seed(passphrase)` = PBKDF2-HMAC-SHA512(NFKD(mnemonic), \"mnemonic\" + NFKD(passphrase), 2048 iterations, 64 bytes). Return it wrapped in `Zeroizing`."
  **Verify:** `cargo test -p zavion-crypto seed_vectors`

- [ ] **2.11** Make the secret un-loggable.
  **Ask Claude:** "Make `Mnemonic` hold its words in `Zeroizing`, implement `Debug` and `Display` to print `Mnemonic(REDACTED)`, and add a test that asserts the debug output contains none of the words. Do the same audit for `Seed`."
  **Verify:** `cargo test -p zavion-crypto redact`
  **Explain:** what goes wrong if `Debug` is derived on key material and the node runs with log aggregation?

- [ ] **2.12** Generate real entropy.
  **Ask Claude:** "Implement `Mnemonic::generate(WordCount)` using `OsRng`. Add a comment explaining why `OsRng` and not a seeded or userspace RNG, and what specifically goes wrong with a weak RNG here."
  **Explain:** name a real wallet that lost funds to a weak RNG. (There are several. Ask Claude.)

- [ ] **2.13** The passphrase trap, documented in code.
  **Ask Claude:** "Add a doc comment to `to_seed` explaining that there is no such thing as a wrong passphrase — every passphrase yields a valid but *different* wallet, so a typo shows an empty wallet and never an error. Add a test proving two different passphrases give two different, both-valid seeds."
  **Explain:** how must the CLI be designed so a user cannot stumble into this? (Answer starts with: confirm the passphrase twice, and show the first derived address before saving.)

- [ ] **2.14** Session quiz.
  **Ask Claude:** "Quiz me on BIP-39. 6 questions. Do not give me the answers. Mark me strictly and tell me what I actually misunderstood, not what I got wrong."
  Log anything below confident into `docs/CONFUSION-LOG.md`.

- [ ] **2.15** Commit and push.
  **Commit:** `git add -A && git commit -m "M2a: BIP-39 mnemonics, official vectors + 49k mutation sweep green" && git push origin main`

---

# Phase 3 — HD derivation and the wallet CLI

**Milestone M2b.** One phrase, an unlimited tree of addresses. This phase
contains the deepest single idea in the first half of the project: **BIP-32 does
not work with Ed25519, and understanding why teaches you elliptic curves.**

- [ ] **3.1** Understand the trap before you build around it.
  **Ask Claude:** "Explain why BIP-32 non-hardened derivation is mathematically impossible with Ed25519. Cover: the linearity property `pubkey(a+b) = pubkey(a) + pubkey(b)` that BIP-32 depends on, what Ed25519 scalar clamping does (`&= 248`, `&= 127`, `|= 64`), and why clamping destroys linearity. Then explain what SLIP-0010 does about it. Use small concrete numbers so I can see the break."
  **Explain:** in one sentence, why can Zavion never have xpub-style watch-only wallets?

- [ ] **3.2** Understand what we lose, and who feels it.
  **Ask Claude:** "Explain hardened vs non-hardened derivation, then the attack: extended public key + one leaked child private key ⇒ the parent private key ⇒ every sibling. Then tell me who in the real world is inconvenienced by Zavion being hardened-only, and how Solana lives with the identical constraint."
  **Explain:** record this trade-off in `docs/02-DESIGN-DECISIONS.md` **in your own words**.

- [ ] **3.3** Master key from seed.
  **Ask Claude:** "Create `crates/zavion-crypto/src/slip10.rs`. Implement `ExtendedKey::from_seed` per SLIP-0010 for ed25519: `I = HMAC-SHA512(key = \"ed25519 seed\", data = seed)`, left 32 bytes = key, right 32 = chain code."
  **Verify:** `cargo test -p zavion-crypto slip10`

- [ ] **3.4** Hardened child derivation, and *only* hardened.
  **Ask Claude:** "Implement `ExtendedKey::derive_child(index)` per SLIP-0010 ed25519: `I = HMAC-SHA512(chain_code, 0x00 || key || index_be)`, hardened only. Make a non-hardened index a **compile-time-visible error type**, not a runtime panic, and document why in the function doc."
  **Verify:** `cargo test -p zavion-crypto derive`

- [ ] **3.5** The official SLIP-0010 vectors.
  **Ask Claude:** "Add every SLIP-0010 ed25519 test vector from the spec, checking chain code, private key and public key at each derivation level."
  **Verify:** `cargo test -p zavion-crypto slip10_vectors` → all green.
  If these pass, your HD derivation is correct. If you skip them, you will find out when a restored wallet is empty.

- [ ] **3.6** The derivation path parser.
  **Ask Claude:** "Create `derivation.rs` with `DerivationPath::from_str` parsing `m/44'/7717'/0'/0'/0'`. Accept both `'` and `h` for hardened. Reject: non-hardened components, missing `m`, empty components (`m//1`), missing prefix (`44'/0'`), out-of-range indices, and trailing slashes. Round-trip `to_string`."
  **Verify:** `cargo test -p zavion-crypto path`
  **Explain:** `7717` is Zavion's chain id used as the BIP-44 coin type. Why does the coin type belong in the path at all?

- [ ] **3.7** The wallet type.
  **Ask Claude:** "Create `Wallet::{from_mnemonic, account(n), address_at(index), addresses(range)}` in `zavion-crypto`, deriving `m/44'/7717'/account'/0'/index'` and producing `Address` values via the existing `Address::from_pubkey_hash`."
  **Verify:** `cargo test -p zavion-crypto wallet`

- [ ] **3.8** Cross-process determinism — the property that actually matters.
  **Ask Claude:** "Write an integration test that derives 100 addresses, then spawns a **fresh subprocess** that restores from the same phrase and derives the same 100, then diffs them byte for byte."
  **Verify:** `cargo test -p zavion-crypto --test determinism`
  **Explain:** why is a fresh process the real test, and in-process repetition not? (Same instinct you will need for reorg testing in Phase 18.)

- [ ] **3.9** The CLI: create a wallet.
  **Ask Claude:** "Create `crates/zavion-cli/src/cmd_wallet.rs` with `zavion wallet new --words 24`. Print the phrase **only** behind an explicit `--show-phrase` flag, exactly as `key inspect --show-secret` already works. Default output is the first address and a warning to back the phrase up."
  **Verify:** `cargo run -p zavion-cli -- wallet new --words 24`

- [ ] **3.10** The CLI: restore and list.
  **Ask Claude:** "Add `zavion wallet restore --phrase-file <path> --count 20` and `zavion wallet addresses --file <keystore> --count 20`. **Never** accept a phrase on argv — only from a file or stdin — and add a doc comment explaining that argv lands in shell history and process listings."
  **Verify:** run both.
  **Explain:** does your shell history now contain a seed phrase? Design so the answer is always no.

- [ ] **3.11** Wire the wallet into the keystore.
  **Ask Claude:** "Make `wallet new` store the **entropy** (not the seed) inside the existing Argon2id + ChaCha20-Poly1305 keystore, with the derivation path and word count bound into the AEAD associated data."
  **Explain:** why store the entropy and not the seed? (You can go entropy → seed, never back.)

- [ ] **3.12** 🏆 The challenge: `zavion wallet audit`.
  **Ask Claude:** "Implement `zavion wallet audit --phrase-file p.txt`: derive the first 100 addresses, re-derive them in a fresh subprocess and diff, then corrupt one word and show the checksum catching it. Print a clean pass/fail report."
  **Verify:** `cargo run -p zavion-cli -- wallet audit --phrase-file p.txt` → all three checks pass.

- [ ] **3.13** The M2 quiz — the gate to Phase 4.
  Answer in writing, without the code:
  1. Why exactly 2048 words, and why 24 rather than 20?
  2. Explain clamping and why it breaks BIP-32 non-hardened derivation.
  3. What can an attacker do with an xpub plus one child private key?
  4. What does Zavion lose by being hardened-only, and who feels that loss?
  5. A user restores and sees zero balance. List *every* possible cause.
  **Ask Claude:** "Mark these strictly. Do not be encouraging. Tell me which answers show I have memorised words rather than understood the mechanism."

- [ ] **3.14** Update the state of the project.
  **Ask Claude:** "Update `README.md` and `docs/LEARNING-LOG.md`: M2 complete, new test count from a real `cargo test --workspace` run, and the wallet commands added to the quick start."
  **Verify:** the number in the README matches what `cargo test --workspace` actually prints. Never write a count you have not run.

- [ ] **3.15** Commit and push.
  **Commit:** `git add -A && git commit -m "M2b: SLIP-0010 HD derivation + wallet CLI, official vectors green" && git push origin main`

---

# Phase 4 — The UTXO lab

**Milestone M3a.** You are going to build the ledger model Zavion **does not
use**. That is not wasted work: you cannot defend a trade-off you have not
implemented, and the L2 milestone uses UTXO-style commitments anyway.

- [ ] **4.1** Understand both models before writing either.
  **Ask Claude:** "Explain UTXO vs the account model to someone who knows how Bitcoin transactions work at a hand-wave level. For each: what 'state' literally is in memory, how a transfer changes it, how you compute a balance, and how each one handles replay. Then quiz me strictly."

- [ ] **4.2** Create the crate.
  **Ask Claude:** "Create `crates/zavion-utxo-lab` in the workspace, depending only on `zavion-primitives` and `zavion-codec`. `#![forbid(unsafe_code)]`. Add it to the workspace members."
  **Verify:** `cargo build --workspace`
  **Explain:** why does this crate depend on *nothing else*, and what would break if it could see `zavion-crypto`?

- [ ] **4.3** `OutPoint` — the pointer to a coin.
  **Ask Claude:** "Implement `OutPoint { txid: Hash256, index: u32 }` with `Encode`/`Decode`, `Ord`, and a compact `Display`. Add tests for canonical round-trip and ordering."
  **Verify:** `cargo test -p zavion-utxo-lab outpoint`

- [ ] **4.4** `TxOut` — the coin itself.
  **Ask Claude:** "Implement `TxOut { value: Amount, script_pubkey: Vec<u8> }` with a hard cap on script length from the codec limits, `Encode`/`Decode`, and a test that an over-long script is rejected at decode time rather than after allocation."
  **Explain:** which bug class is that last test defending against, and where have you already defended it once?

- [ ] **4.5** The UTXO set.
  **Ask Claude:** "Implement `UtxoSet` over a `BTreeMap<OutPoint, TxOut>` with `add`, `spend`, `get`, `len`, and `total_value`. Use `BTreeMap` not `HashMap` and document why in one line."
  **Explain:** why `BTreeMap`? (Deterministic iteration order. In a blockchain, `HashMap` iteration order is a consensus bug waiting to happen — and it is the exact thing you will have to eliminate again for the simulator in Phase 17.)

- [ ] **4.6** Atomic application.
  **Ask Claude:** "Implement `UtxoSet::apply(tx)` that spends all inputs and adds all outputs **as one unit** — if any input is missing or already spent, the whole thing fails and the set is untouched. Test the partial-failure case explicitly."
  **Verify:** `cargo test -p zavion-utxo-lab atomic`

- [ ] **4.7** Rollback.
  **Ask Claude:** "Implement `UtxoSet::rollback(undo)` restoring the exact prior set, with an `UndoData` type recording spent outputs and created outpoints. Test that apply-then-rollback gives a byte-identical set."
  **Explain:** why does this exist now, three phases before there is any such thing as a reorg?

- [ ] **4.8** Double-spend rejection.
  **Ask Claude:** "Write adversarial tests: spending the same outpoint twice in one tx, spending it in two txs, spending a non-existent outpoint, spending one already spent in this batch. All rejected."
  **Verify:** `cargo test -p zavion-utxo-lab double_spend`

- [ ] **4.9** The conservation invariant.
  **Ask Claude:** "Write a `proptest`: for any randomly generated valid transaction over a random UTXO set, `sum(inputs) − sum(outputs) == fee`, always, with no overflow. Generate adversarial values near `u64::MAX` and near the supply cap."
  **Verify:** `cargo test -p zavion-utxo-lab --release conservation`
  This is the first true *conservation of money* test. Every ledger you write from here gets one.

- [ ] **4.10** Dust.
  **Ask Claude:** "Add a `dust_threshold` calculation: the value below which an output costs more to spend than it is worth, given a fee rate. Test the boundary exactly."
  **Explain:** what happens to a chain with no dust rule, over years?

- [ ] **4.11** Build a realistic wallet fixture.
  **Ask Claude:** "Add a test helper that generates a realistic wallet of 200 UTXOs with a log-normal value distribution — lots of small, a few large — seeded for reproducibility. Phase 5's measurements depend on this being realistic."

- [ ] **4.12** Session quiz.
  **Ask Claude:** "Quiz me on the UTXO model. 6 questions, strict marking, no answers up front. Include at least one question I will probably get wrong."

- [ ] **4.13** Commit and push.
  **Commit:** `git add -A && git commit -m "M3a: UTXO lab — set, atomic apply, rollback, conservation property" && git push origin main`

---

# Phase 5 — Coin selection, measured

**Milestone M3b.** The most interesting algorithm in the first half of the
project, and the phase that ends with you making Zavion's single biggest design
decision with evidence rather than vibes.

- [ ] **5.1** Understand the problem.
  **Ask Claude:** "Explain coin selection as an optimisation problem. What are we actually minimising — fees, change outputs, UTXO set growth, privacy leakage? Why do those four conflict? Show me a concrete case where the cheapest selection is the worst one."

- [ ] **5.2** The naive baseline.
  **Ask Claude:** "Implement `select_largest_first` — the obvious approach. Then write down, in the doc comment, exactly what is wrong with it for privacy and for UTXO set size."
  You need a baseline to measure against. Build the bad one first, on purpose.

- [ ] **5.3** Knapsack with randomised rounds.
  **Ask Claude:** "Implement Bitcoin's randomised knapsack fallback: 1000 rounds of random subset accumulation, keeping the best result that covers the target."
  **Verify:** `cargo test -p zavion-utxo-lab knapsack`

- [ ] **5.4** ✋ **Write this one yourself.** Branch and bound.
  **Ask Claude:** "Explain Bitcoin Core's branch-and-bound coin selection: the search tree, the two branches at each node (include/omit), the bound that prunes, and the exact-match window. Give me the signature, the pruning condition and the tests — **do not write the search itself.** I am writing it."
  **Verify:** your implementation passes.
  This is the hard-10%-by-hand step for M3. Depth-first search with pruning is a genuinely transferable skill.

- [ ] **5.5** Never overspend.
  **Ask Claude:** "Property test: across 10,000 random wallets and targets, no selector ever returns a set summing to less than the target, and no selector ever returns a duplicate outpoint."
  **Verify:** `cargo test -p zavion-utxo-lab --release selection_props`

- [ ] **5.6** 🏆 The challenge: measure, do not assert.
  **Ask Claude:** "Write a benchmark harness over the 200-UTXO fixture, running 10,000 random payment requests through all three selectors, reporting: % changeless transactions, mean input count, mean fee, and resulting UTXO set size. Output a markdown table."
  **Verify:** `cargo run -p zavion-utxo-lab --release --bin selection_bench`
  Branch-and-bound should produce changeless transactions noticeably more often. **If it does not, your implementation is wrong** — do not rationalise the number.

- [ ] **5.7** Write the comparison in your own words.
  **Ask Claude:** "Create `docs/03-ledger-models.md` with a skeleton: UTXO vs accounts, the four trade-offs, why Zavion chooses accounts, and my measured coin-selection results. Write **section headings and the measurement table only** — leave the prose for me."
  Then write the prose yourself. This document is a portfolio piece and an interview answer.

- [ ] **5.8** Make the account decision, formally.
  **Explain:** you have now implemented UTXO. Write into `docs/02-DESIGN-DECISIONS.md`, in your own words: why Zavion uses accounts, what it costs (parallel validation, privacy hygiene, replay-by-construction), and what would make you revisit it.
  That last line is the one people skip and the one that matters most — it turns a decision into something reviewable rather than permanent by inertia.

- [ ] **5.9** Answer interview question #3.
  Out loud, no notes: *"Why did you choose accounts over UTXO?"* You have earned this answer now. Most people who claim it have not.

- [ ] **5.10** Read the real thing.
  Open `bitcoin/bitcoin` → `src/wallet/coinselection.cpp` and read branch-and-bound in production. You just wrote it; now see how it looks after fifteen years of adversarial reality.
  Log anything surprising into `docs/CONFUSION-LOG.md`.

- [ ] **5.11** Session quiz.
  **Ask Claude:** "Quiz me on coin selection and ledger models. 8 questions, strict. Include the trade-off questions, not just the mechanical ones."

- [ ] **5.12** Commit and push.
  **Commit:** `git add -A && git commit -m "M3b: branch-and-bound coin selection + measured comparison; accounts chosen" && git push origin main`

---

# Phase 6 — The transaction and the sighash

**Milestone M4a.** The first piece of *consensus* data structure. Everything you
build from here hashes it, signs it, or validates it.

> **The single most important idea in this phase:** the signature covers a
> *different* hash from the transaction id. Get this backwards and you build a
> chain where signatures are replayable.

- [ ] **6.1** Understand sighash vs txid.
  **Ask Claude:** "Explain why a transaction's signature cannot cover the transaction id. Show me the circularity concretely. Then show me the opposite mistake — a txid that does not cover the signature — and walk me through the malleability attack it enables, step by step, with a wallet losing money at the end."
  **Explain:** draw both hashes and what each covers, from memory.

- [ ] **6.2** Create the types crate.
  **Ask Claude:** "Create `crates/zavion-types` depending on `zavion-primitives`, `zavion-codec` and `zavion-crypto`. Add to workspace members. `#![forbid(unsafe_code)]`."
  **Verify:** `cargo build --workspace`

- [ ] **6.3** The transaction struct.
  **Ask Claude:** "Implement `Transaction { chain_id: u64, nonce: u64, max_fee: Amount, tip: Amount, gas_limit: u64, to: Option<Address>, value: Amount, data: Vec<u8>, valid_until: u64 }` in `transaction.rs`, with canonical `Encode`/`Decode`. `data` gets a hard length cap from the codec limits."
  **Explain:** what does `to: None` mean, and which milestone makes it useful?

- [ ] **6.4** The sighash — its own file, because it is that important.
  **Ask Claude:** "Create `sighash.rs`. Implement `Transaction::sighash()` = `tagged(Zavion/SigHash/v1, encode(all fields except the signature))`. Document field-by-field what is covered and why each one must be."
  **Verify:** `cargo test -p zavion-types sighash`

- [ ] **6.5** The every-field-matters test.
  **Ask Claude:** "Write a test that mutates **every single field** of a transaction one at a time — including a one-bit change in `data` and a one-zep change in `value` — and asserts every mutation produces a different sighash. Use a table so a newly added field fails the test until it is covered."
  **Verify:** `cargo test -p zavion-types sighash_covers_everything`
  That last clause is the real engineering: the test must *fail* when someone adds a field and forgets it.

- [ ] **6.6** The signed transaction and the txid.
  **Ask Claude:** "Implement `SignedTransaction { tx, pubkey, signature }` with `txid()` = `tagged(Zavion/TxId/v1, encode(everything INCLUDING the signature))`, and `verify()` using `verify_strict`."
  **Verify:** `cargo test -p zavion-types txid`

- [ ] **6.7** Replay protection, all three layers.
  **Ask Claude:** "Add validation: `chain_id` must match the network, `valid_until` must be ≥ current height, and document where the nonce check happens (state, not here). For each of the three, add a test that removing it enables a concrete attack, and name the attack in the test name."
  **Explain:** what happened to Ethereum after the DAO fork, and which EIP fixed it?

- [ ] **6.8** Canonical encoding, enforced.
  **Ask Claude:** "Add a test asserting that any transaction that decodes successfully re-encodes to **byte-identical** input. Then add adversarial cases: trailing bytes, non-minimal varints in `nonce`, an over-long `data` field, and a truncated signature."
  **Verify:** `cargo test -p zavion-types canonical`

- [ ] **6.9** Signing end to end.
  **Ask Claude:** "Implement `Transaction::sign(&SecretKey) -> SignedTransaction` and a test that a signature verifies for exactly that payload and for nothing else: change the chain id → invalid, change one zep of value → invalid, swap the pubkey → invalid."

- [ ] **6.10** The receipt.
  **Ask Claude:** "Implement `Receipt { txid, success: bool, gas_used: u64, logs: Vec<Log>, output: Vec<u8> }` in `receipt.rs` with canonical encoding, and a `receipts_root` helper using the existing RFC 6962 merkle tree."
  **Explain:** why does the *outcome* of a transaction need to be committed to in the block header?

- [ ] **6.11** Wire it to the CLI.
  **Ask Claude:** "Add `zavion tx build`, `zavion tx sign` and `zavion tx decode` so I can construct, sign and inspect a transaction by hand from the command line. `tx decode` prints every field plus both hashes."
  **Verify:** build one, sign it, decode it, and read the output until every field makes sense.

- [ ] **6.12** Balance check before execution.
  **Ask Claude:** "Add a validation stub that rejects `value + max_fee * gas_limit > balance` **before** any execution, and explain in the doc comment why checking after execution is too late."

- [ ] **6.13** Break it on purpose.
  **Ask Claude:** "Temporarily make `txid()` exclude the signature. Show me which tests go red and then show me, concretely, how an attacker uses that to make my wallet think a payment failed."
  **Verify:** red, then `git checkout .`

- [ ] **6.14** Session quiz.
  **Ask Claude:** "Quiz me on transactions, sighash vs txid, and replay protection. 8 questions, strict marking."

- [ ] **6.15** Commit and push.
  **Commit:** `git add -A && git commit -m "M4a: Transaction, sighash, txid, replay protection (3 layers)" && git push origin main`

---

# Phase 7 — Fees, and your first fuzzer

**Milestone M4b.** EIP-1559-shaped fees, then the tool that finds bugs your unit
tests cannot — because it does not share your assumptions.

- [ ] **7.1** Understand why first-price auctions are bad.
  **Ask Claude:** "Explain why a first-price fee auction makes users overpay and guess, and how EIP-1559's base fee + tip fixes it. Then explain why the base fee is **burned** rather than paid to the miner — what attack does burning prevent?"
  **Explain:** answer that last question out loud. It is a great interview answer.

- [ ] **7.2** The base fee algorithm.
  **Ask Claude:** "Create `fee.rs`. Implement the base fee update: target 50% block fullness, max ±12.5% change per block, all in integer arithmetic with no floats and no overflow. Document the exact formula."
  **Verify:** `cargo test -p zavion-types base_fee`
  **Explain:** why can there be no floating point anywhere in this function?

- [ ] **7.3** Convergence test.
  **Ask Claude:** "Test that with 100% full blocks the base fee rises geometrically and converges to a level that empties the queue, and with empty blocks it decays to the floor. Assert the exact per-block ratio, not a rough trend."

- [ ] **7.4** Effective fee.
  **Ask Claude:** "Implement `effective_fee = min(max_fee, base_fee + tip)` with a test that a transaction whose `max_fee` is below the current base fee is *invalid*, not merely low priority."

- [ ] **7.5** Fee on canonical size.
  **Ask Claude:** "Make intrinsic gas depend on the **canonical encoded size** via `encoded_len()`, never a decoded or in-memory size. Add a test that a transaction's fee is identical before and after an encode/decode round trip."
  **Explain:** why would computing fees on a decoded size be exploitable?

- [ ] **7.6** Overflow, everywhere.
  **Ask Claude:** "Property test: `max_fee * gas_limit + value` never overflows or silently wraps, across adversarial values near `u64::MAX` and near the 10^16 zep supply cap. It must return an error, not panic and not wrap."

- [ ] **7.7** Set up cargo-fuzz.
  **Ask Claude:** "Create `testing/fuzz` with `cargo fuzz init`, and add it to `.gitignore` appropriately so corpora are not committed but targets are."
  **Verify:** `cargo fuzz list`

- [ ] **7.8** 🏆 The challenge: the malleability fuzzer.
  **Ask Claude:** "Write the fuzz target `decode_transaction` asserting: (1) never panic on any input, (2) anything that decodes must re-encode **byte-identically**, (3) never allocate unboundedly. Explain in comments why assertion 2 is the malleability guarantee expressed as a fuzz property."
  **Verify:** `cargo fuzz run decode_transaction -- -max_total_time=600`
  **Expect it to find something.** If it runs ten minutes clean on the first try, be suspicious that the target is not reaching your decoder.

- [ ] **7.9** Fuzz what you already built.
  **Verify:** add and run targets for `varint`, `bech32m` and `sha256_ref`. Ten minutes each.
  These are already well-tested. Running the fuzzer over them tells you whether your fuzz *harness* is real.

- [ ] **7.10** Fix and regress.
  **Ask Claude:** "For every crash the fuzzer found: fix it, then add the crashing input as a permanent unit test with a comment saying the fuzzer found it and on what date."
  A fuzz crash that becomes a unit test can never come back. A fuzz crash that is only fixed can.

- [ ] **7.11** Fuzzing in CI.
  **Ask Claude:** "Add a CI job that runs each fuzz target for 60 seconds on every push, and a weekly scheduled job that runs each for 30 minutes."

- [ ] **7.12** Read the sources.
  Read EIP-155 and EIP-1559. They are short and you have now implemented both. This is the fastest reading you will ever do.

- [ ] **7.13** Commit and push.
  **Commit:** `git add -A && git commit -m "M4b: EIP-1559 fee market + cargo-fuzz on every decoder" && git push origin main`

---

# Phase 8 — Headers, blocks, genesis

**Milestone M5a.** The header/body split is the reason light clients can exist.
Genesis is the network's identity.

- [ ] **8.1** Understand the split.
  **Ask Claude:** "Explain why a block is split into a fixed-size header and a variable body. Cover: what the header commits to, why a phone can sync 100 bytes per block instead of 4 MB, and what a light client can and cannot verify. Then explain why Zavion puts `state_root` in the header when Bitcoin does not, and what that buys."
  **Explain:** what can an Ethereum light client prove that a Bitcoin light client cannot?

- [ ] **8.2** The header.
  **Ask Claude:** "Implement `BlockHeader { version: u32, prev_hash, merkle_root, state_root, receipts_root, timestamp: u64, height: u64, bits: CompactTarget, nonce: u64 }` in `zavion-types/src/header.rs`, with canonical encoding and `hash()` = `tagged(Zavion/BlockHeader/v1, encode(header))`."
  **Verify:** `cargo test -p zavion-types header`

- [ ] **8.3** Prove the header is fixed-size.
  **Ask Claude:** "Add a test asserting `encoded_len()` is a compile-time constant, identical for every possible header value — including `height` 0 and `u64::MAX`. If any field uses a varint, that test must fail."
  **Explain:** what breaks — simultaneously — if the header is variable-size? (Mining and light clients. Both.)

- [ ] **8.4** The block.
  **Ask Claude:** "Implement `Block { header, transactions: Vec<SignedTransaction> }` with a hard cap on transaction count and total encoded size, and a `merkle_root()` computed over txids using the existing RFC 6962 tree."

- [ ] **8.5** Root/order consistency.
  **Ask Claude:** "Add a test that `block.header.merkle_root` matches a root recomputed over `block.transactions` **in stored order**, and a test that swapping any two transactions invalidates the block."
  **Explain:** why is transaction *order* part of consensus and not an implementation detail?

- [ ] **8.6** Genesis, hardcoded.
  **Ask Claude:** "Create `genesis.rs` with a deterministic genesis per network, committing to the initial allocation. Hardcode the expected genesis **hash bytes** as a constant per network, and add a test that the constructor reproduces those exact bytes."
  **Verify:** `cargo test -p zavion-types genesis`
  **Explain:** why hardcode the bytes *and* the code that generates them, rather than trusting the code?

- [ ] **8.7** Genesis as network identity.
  **Ask Claude:** "Add a test that mainnet, testnet and devnet genesis hashes are all different, and a doc comment explaining that nodes with different genesis hashes must refuse to peer — the cheapest possible partition check, costing one comparison."

- [ ] **8.8** Decide the genesis allocation. **Protocol decision.**
  **Ask Claude:** "Give me the options for Zavion's genesis allocation — pure fair launch, premine, or hybrid — with the technical *and* reputational consequences of each. Do not choose for me."
  **Explain:** record your choice and reasoning in `docs/02-DESIGN-DECISIONS.md` in your own words.

- [ ] **8.9** The chain type.
  **Ask Claude:** "Create `crates/zavion-consensus` with `chain.rs`: an in-memory chain that holds headers by hash, tracks a tip, and can extend by one block with parent-linkage validation only. No PoW yet."
  **Verify:** `cargo build --workspace`

- [ ] **8.10** Header round-trip, byte-identical.
  **Ask Claude:** "Property test: 10,000 random headers each encode → decode → encode to byte-identical output, and their hashes are stable across the round trip."

- [ ] **8.11** The mutation test.
  **Ask Claude:** "Build a 1000-block in-memory chain. Then write a test that mutates any single field of any single header and asserts the chain fails validation **from that block onward**, and that the failure is reported at the right height."
  **Verify:** `cargo test -p zavion-consensus --release chain_mutation`

- [ ] **8.12** Timestamp sanity, stubbed.
  **Ask Claude:** "Add timestamp validation stubs — median-of-last-11 and network-time + 2 hours — that currently only check monotonicity, with a `// M6: full rules in phase 11` comment. Add the tests now, marked `#[ignore]`."
  Writing the test before the feature means you cannot forget the feature.

- [ ] **8.13** Session quiz.
  **Ask Claude:** "Quiz me on headers, blocks and genesis. 7 questions, strict. Include one about what a light client can prove."

- [ ] **8.14** Commit and push.
  **Commit:** `git add -A && git commit -m "M5a: header, block, genesis (hash pinned), 1000-block chain validates" && git push origin main`

---

# Phase 9 — Account state and the chain

**Milestone M5b.** The ledger Zavion actually uses. This is where `state_root`
stops being a field name and starts being a commitment.

- [ ] **9.1** Understand state roots.
  **Ask Claude:** "Explain what a state root is and why it must be a commitment to *every* account balance. Then explain why we cannot just re-hash the whole state every block, and what an incremental trie does about it. Compare a Merkle Patricia Trie to a sparse Merkle tree for our use."

- [ ] **9.2** Create the state crate.
  **Ask Claude:** "Create `crates/zavion-state` depending on primitives, codec, crypto and types. Add to workspace."

- [ ] **9.3** The account.
  **Ask Claude:** "Implement `Account { nonce: u64, balance: Amount, code_hash: Hash256, storage_root: Hash256 }` with canonical encoding. `code_hash` and `storage_root` are for Phase 22 — document that and give them well-defined empty values now."
  **Explain:** why include fields you will not use for another 13 phases?

- [ ] **9.4** The state traits.
  **Ask Claude:** "Define `StateReader { account, balance, nonce, storage }` and `StateWriter: StateReader { apply(tx) -> Receipt, commit() -> Hash256, revert(undo) }`. Write the traits and a fake in-memory implementation for tests **before** any real implementation."
  **Explain:** why write the trait and a fake first? (Because you cannot test consensus deterministically if it is welded to a real disk and a real network — and Phase 17 depends entirely on this.)

- [ ] **9.5** Transaction application.
  **Ask Claude:** "Implement `apply`: check nonce equals the account nonce exactly, check `balance >= value + gas_limit * max_fee`, deduct, credit the recipient, increment the nonce, burn the base fee, pay the tip to the producer, and return a `Receipt`. Every arithmetic operation checked."
  **Verify:** `cargo test -p zavion-state apply`

- [ ] **9.6** The conservation invariant, again.
  **Ask Claude:** "Property test: applying any sequence of valid transactions changes total supply by **exactly** `−burned`, and applying a block changes it by exactly `block_reward − burned`. Test with adversarial values near the supply cap."
  **Verify:** `cargo test -p zavion-state --release conservation`
  This is the only invariant that truly matters. If this test is weak, nothing else you write can save you.

- [ ] **9.7** The state trie.
  **Ask Claude:** "Implement an incremental Merkle Patricia Trie over `Address -> Account`, with `commit()` returning the root and only rehashing paths that changed. Test that inserting the same accounts in different orders yields the identical root."
  **Explain:** why must the root be independent of insertion order?

- [ ] **9.8** Undo data.
  **Ask Claude:** "Implement `UndoLog` capturing the prior value of every account touched. Property test: apply a block, then revert, and the state root is byte-identical to before."
  **Verify:** `cargo test -p zavion-state --release undo`

- [ ] **9.9** Merkle proofs of balance.
  **Ask Claude:** "Implement `prove_account(address) -> Proof` and `verify_account_proof(root, address, account, proof)`. Test every proof against a wrong root, a wrong account, and a tampered path."
  This is what makes the Phase 20 browser demo possible. Build it correctly now.

- [ ] **9.10** Wire state into the chain.
  **Ask Claude:** "Make `Chain::extend` execute the block's transactions against state, compute the `state_root` and `receipts_root`, and reject the block if either does not match the header."
  **Explain:** why must a node compute the roots itself rather than trusting the header?

- [ ] **9.11** 🏆 The challenge, part 1.
  **Ask Claude:** "Implement `zavion chain simulate --blocks 1000` producing a valid in-memory chain with real transactions between generated accounts, seeded and reproducible."
  **Verify:** `cargo run -p zavion-cli --release -- chain simulate --blocks 1000`

- [ ] **9.12** 🏆 The challenge, part 2.
  **Ask Claude:** "Implement `zavion chain verify` that re-validates **every rule from genesis** — parent links, merkle roots, state roots, receipts roots, nonces, balances, supply — and reports the first failure with the height and the exact rule."
  **Verify:** simulate 1000 blocks, verify them, then corrupt one byte of one block and watch verify catch it at the right height.

- [ ] **9.13** Session quiz.
  **Ask Claude:** "Quiz me on account state, state roots and conservation. 8 questions, strict. Ask me at least one question I cannot answer from memory yet."

- [ ] **9.14** Commit and push.
  **Commit:** `git add -A && git commit -m "M5b: account state, MPT state root, undo log, chain simulate + verify" && git push origin main`

---

# Phase 10 — Mining: the chain comes alive ⛏️

**Milestone M6a.** Everything before this was infrastructure. Here your machine
burns electricity to create money, and the chain starts defending itself.

**This is the emotional payoff.** It is also where the thing stops being a
program and starts being a *chain*.

- [ ] **10.1** Understand mining as a Poisson process.
  **Ask Claude:** "Explain why block times are exponentially distributed, given that each hash is an independent Bernoulli trial. With a 15-second target, tell me what fraction of blocks arrive more than 15 seconds apart, more than 30, and more than 120. Then tell me why a beginner who 'fixes' a 90-second gap has just introduced an oscillation."
  **Explain:** ~37% of blocks arrive later than target. Why is that the *normal* case and not a bug?

- [ ] **10.2** The PoW check.
  **Ask Claude:** "Create `crates/zavion-consensus/src/pow.rs`. Implement `check_pow(header) -> bool` = `U256(sha256d(header)) <= bits.to_target()`, using the existing `CompactTarget::is_met_by`. Test against known nBits values."
  **Verify:** `cargo test -p zavion-consensus pow`

- [ ] **10.3** Work, not length.
  **Ask Claude:** "Create `work.rs`. Implement `work(bits) = 2^256 / (target + 1)` using the `(~t)/(t+1) + 1` identity already in `zavion-primitives`, and `chain_work` as the running sum from genesis. Test against known Bitcoin chain-work values at specific heights."
  **Explain:** why is "longest chain" a misnomer, and what is the rule actually called? Say it correctly — it signals you read the code and not the blog posts.

- [ ] **10.4** ✋ **Write this one yourself.** The mining loop.
  **Ask Claude:** "Explain the mining loop: serialize the header once, then patch **only the nonce bytes in place** for each attempt instead of re-serializing. Tell me where the nonce sits in the byte layout. Give me the signature and tests — **do not write the loop.** I am writing it."
  **Verify:** your loop finds a block on an easy devnet target.
  **Explain:** why is re-serializing per attempt a 10–100× performance difference?

- [ ] **10.5** The miner.
  **Ask Claude:** "Create `crates/zavion-node` with `miner.rs`: assemble a candidate block from a transaction source, set the coinbase to the block reward chosen in step 0.11, mine, and return the sealed block. Make it cancellable so a new tip aborts the current attempt."
  **Explain:** why must a miner abandon its current attempt the instant a valid new block arrives?

- [ ] **10.6** The coinbase.
  **Ask Claude:** "Implement the coinbase transaction: the only transaction that creates value. Add tests that a block whose coinbase exceeds `reward + collected_tips` is rejected, and that the subsidy follows the emission schedule from step 0.11 exactly at every halving/decay boundary."
  **Verify:** `cargo test -p zavion-consensus coinbase`
  This is the *only* place money is created. Test it like the supply depends on it, because it does.

- [ ] **10.7** Mine your first block.
  **Verify:** `cargo run -p zavion-cli --release -- node --devnet --mine`
  Watch it print a block. **Screenshot this.** It is the moment the project became a blockchain.

- [ ] **10.8** Prove the distribution.
  **Ask Claude:** "Mine 1000 devnet blocks, record inter-block times, and emit a CSV plus an ASCII histogram. Add a statistical test (Kolmogorov–Smirnov or chi-squared) asserting the times fit an exponential distribution."
  **Verify:** `cargo run -p zavion-cli --release -- chain mine-bench --blocks 1000`
  **Explain:** if your histogram is *not* exponential, what did you get wrong?

- [ ] **10.9** Reject bad PoW.
  **Ask Claude:** "Adversarial tests: a block whose hash exceeds target is rejected; a block with a valid hash but a mutated body is rejected; a block claiming easier `bits` than the retarget rules allow is rejected."

- [ ] **10.10** Hashrate reporting.
  **Ask Claude:** "Add `zavion_hashrate` measurement and print it during mining, plus a `zavion node --benchmark-hash` command reporting hashes per second."
  You need this number for Phase 11's hashrate-shock experiment.

- [ ] **10.11** Mining in parallel.
  **Ask Claude:** "Parallelise the miner across N threads with disjoint nonce ranges and a shared cancellation flag. Add a test that two threads never test the same nonce, and measure the speedup."
  **Explain:** why is nonce-space partitioning safe here when most parallelism in consensus code is dangerous?

- [ ] **10.12** Break it on purpose.
  **Ask Claude:** "Temporarily change `chain_work` to sum block *counts* rather than work. Then construct a chain with many easy blocks and show me it beating a chain with fewer hard blocks. That is the classic bug — show me the exact attack it enables."
  **Verify:** red, then `git checkout .`

- [ ] **10.13** Session quiz.
  **Ask Claude:** "Quiz me on proof of work, Poisson processes and cumulative work. 8 questions, strict marking."

- [ ] **10.14** Commit and push.
  **Commit:** `git add -A && git commit -m "M6a: proof of work, mining loop, coinbase, 1000 blocks mined ⛏️" && git push origin main`

---

# Phase 11 — Difficulty, timestamps, fork choice

**Milestone M6b.** Keeping block time stable while hash power changes, and
choosing between competing chains. Get the off-by-one wrong here and it is
consensus forever — Bitcoin's famous retarget off-by-one can never be fixed.

- [ ] **11.1** Understand retargeting.
  **Ask Claude:** "Explain difficulty retargeting: `new_target = old_target * actual_timespan / expected_timespan`, why it is clamped to 4×, and what oscillation looks like without the clamp. Zavion retargets every 120 blocks with a 4× clamp — show me the arithmetic with real numbers for a 10× hashrate spike."

- [ ] **11.2** ✋ **Write this one yourself.** The retarget calculation.
  **Ask Claude:** "Give me the signature, the clamp constants and the tests for `next_target(first_header, last_header)` — **do not write the body.** Warn me specifically about the off-by-one: which timestamps span the window, `n` intervals or `n−1`?"
  **Verify:** your implementation passes. **Get the off-by-one right the first time** — you cannot fix it later.

- [ ] **11.3** Clamp tests, both directions.
  **Ask Claude:** "Test that the adjustment clamps at **exactly** 4× harder and exactly 4× easier, at the boundary and one unit either side. Test that the target never exceeds the network's `max_target` floor."
  **Verify:** `cargo test -p zavion-consensus retarget`

- [ ] **11.4** Differential test against Bitcoin.
  **Ask Claude:** "Take real Bitcoin retarget events from history — the block heights, timestamps and resulting nBits — and assert my algorithm produces Bitcoin's actual answers when configured with Bitcoin's window and target time."
  **Verify:** `cargo test -p zavion-consensus bitcoin_retargets`
  Anchoring to 17 years of public record beats anchoring to your own opinion. Same instinct as the genesis merkle root.

- [ ] **11.5** The median-time rule.
  **Ask Claude:** "Create `timestamp.rs`. Implement: a block's timestamp must exceed the **median of the last 11** block timestamps, and must not exceed network-adjusted time + 2 hours. Test that a single lying miner cannot move the median, and that they would need to control the majority of the last 11."
  **Explain:** why median-of-11 rather than "greater than the parent"?

- [ ] **11.6** The time-warp attack.
  **Ask Claude:** "Write a test that simulates a time-warp attack — manipulating timestamps across a retarget boundary to drive difficulty down — and asserts my rules defeat it. Explain in the test comment exactly which rule stops it."
  **Verify:** `cargo test -p zavion-consensus time_warp`

- [ ] **11.7** Fork choice.
  **Ask Claude:** "Implement `fork_choice(a, b)` comparing cumulative work, with a deterministic tie-break (first-seen, then lexicographic hash) documented as a consensus rule. Property test: a chain with more work **always** wins, regardless of length or arrival order."
  **Verify:** `cargo test -p zavion-consensus --release fork_choice`

- [ ] **11.8** 🏆 The challenge: the hashrate shock.
  **Ask Claude:** "Build `zavion chain difficulty-sim`: mine at baseline hashrate for 500 blocks, spike 10× for 500 blocks, drop back, and emit a CSV of height, difficulty, and inter-block time. Include an ASCII chart in the terminal output."
  **Verify:** run it, and read the CSV. Difficulty must converge back to target within roughly 2–3 retarget windows.

- [ ] **11.9** Make the graph.
  **Ask Claude:** "Write a tiny standalone HTML file that renders the difficulty-sim CSV as two line charts — difficulty over height, and inter-block time over height. No external CDN; inline everything."
  **Verify:** open it. **This graph is your best portfolio artifact so far.** A chart of your own chain's difficulty responding correctly to a hashrate shock is worth more in an interview than any amount of "I built a blockchain."

- [ ] **11.10** Understand selfish mining.
  **Ask Claude:** "Explain selfish mining and why it is profitable at roughly 25–33% hashrate rather than 51%. Then explain why '6 confirmations is safe' is a probability statement, not a proof, and what it assumes."
  Read Eyal & Sirer, *Majority is not Enough*. It is short.

- [ ] **11.11** Decide the finality and reorg limits. **Protocol decisions.**
  **Ask Claude:** "Help me decide two numbers with explicit trade-offs, do not choose for me: (a) the finality depth below which undo logs are pruned, and (b) the maximum reorg depth we refuse to attempt and alert on instead."
  **Explain:** record both, with reasoning, in `docs/02-DESIGN-DECISIONS.md`.

- [ ] **11.12** Interview question #5.
  Out loud: *"Show me the most dangerous line of code in your repo and tell me why."*
  You now have several honest candidates: the coinbase subsidy, the retarget clamp, `verify_strict`, the tip write ordering coming in Phase 12. Pick one and defend it.

- [ ] **11.13** Read `src/pow.cpp`.
  Open `bitcoin/bitcoin` → `src/pow.cpp`. It is about 80 lines and secures roughly a trillion dollars. You just wrote the same thing. Read every line and note the differences in `docs/CONFUSION-LOG.md`.

- [ ] **11.14** The M6 quiz — the gate.
  **Ask Claude:** "Quiz me on proof of work, difficulty adjustment, timestamps and fork choice. 12 questions, strict marking, no answers first. This is a milestone gate — tell me plainly if I am not ready to continue."
  **Score 8+/12 to continue.**

- [ ] **11.15** Update everything and push. 🎉
  **Ask Claude:** "Update `README.md` and `docs/LEARNING-LOG.md`: M6 complete, real test count from an actual run, the difficulty graph embedded, and the mining commands in the quick start."
  **Commit:** `git add -A && git commit -m "M6b: difficulty retarget, median-time rule, fork choice by work" && git push origin main`

  > **Milestone: you have built a working blockchain.** Mining, blocks, proof of
  > work, correct difficulty adjustment, a chain that defends itself. This is
  > legitimate finish line #1. If you stopped here, the sentence *"I built a
  > blockchain"* would be true — and more than most people who say it can claim.

---

# Phase 12 — Persistent storage with redb

**Milestone M7a.** Until now everything lived in memory. A node that forgets the
chain when you close the terminal is a demo. This phase makes it real — and the
ordering rule in step 12.7 is the single most unforgiving rule in the project.

- [ ] **12.1** Understand why redb, and why not the others.
  **Ask Claude:** "Compare redb, RocksDB, LMDB and sled for a blockchain's access pattern — batched atomic writes of one block at a time, plus heavy concurrent reads from RPC and sync. Explain MVCC snapshot reads and why they matter here. Then explain why LSM's advantage is not our workload, and why pure Rust matters specifically on my Windows GNU toolchain."
  **Explain:** what would adding RocksDB cost you *on this machine*, concretely?

- [ ] **12.2** Create the storage crate.
  **Ask Claude:** "Create `crates/zavion-storage` depending on primitives, codec, types, state and `redb`. Add to workspace. Watch for GNU-toolchain linker issues and tell me immediately if any appear."
  **Verify:** `cargo build --workspace`

- [ ] **12.3** The schemas.
  **Ask Claude:** "Define redb tables: `blocks: Hash256 -> Block bytes`, `headers: Hash256 -> Header bytes`, `height_index: u64 -> Hash256` (canonical chain only), `accounts: Address -> Account`, `tx_index: Hash256 -> (block_hash, index)`, `undo: Hash256 -> UndoLog`, `meta: &str -> tip | genesis | schema_version`. One test per table for round-tripping."
  **Verify:** `cargo test -p zavion-storage schemas`

- [ ] **12.4** Schema versioning.
  **Ask Claude:** "Write the schema version into `meta` at creation. On open, if the version does not match, **refuse to open with a clear error** — never migrate silently and never open anyway."
  **Explain:** what happens to a node that opens a database written by an incompatible version and just carries on?

- [ ] **12.5** Implement the `BlockStore` trait.
  **Ask Claude:** "Implement the `BlockStore` trait — `put_block`, `block`, `header`, `canonical_hash`, `tip`, `apply_block_atomic` — over redb. Keep the trait in `zavion-storage` and make the in-memory fake from Phase 9 implement it too."

- [ ] **12.6** Understand the atomicity requirement.
  **Ask Claude:** "Applying a block touches the block store, the state map, the tx index and the chain tip. Walk me through exactly what a node looks like if the process dies between any two of those. Then explain why writing the tip last makes a crash mean 'the block simply never happened'."

- [ ] **12.7** ⚠️ The tip is the commit point.
  **Ask Claude:** "Implement `apply_block_atomic` as **one** redb write transaction, in this order: block bytes, header, accounts, tx index entries, undo log, and the chain tip **last, always**. Add a comment marking the tip write as the commit point. Then add a test that asserts the tip is never ahead of the data it points to."
  **Verify:** `cargo test -p zavion-storage tip_ordering`
  **Explain:** this is the one unforgivable ordering bug in database work. Why is a write-ahead log the same discipline?

- [ ] **12.8** Undo log persistence.
  **Ask Claude:** "Persist the `UndoLog` per block hash. Test that loading an undo log and applying it restores the exact prior state root, across a process restart."

- [ ] **12.9** Prune the undo history.
  **Ask Claude:** "Implement pruning of undo logs below the finality depth chosen in step 11.11, and test that pruning never removes anything a legal reorg could need."
  **Explain:** what happens to a node with unbounded undo history, after a year?

- [ ] **12.10** Concurrent reads during a write.
  **Ask Claude:** "Write a test that spawns a reader thread doing repeated `tip` + `block` reads while a writer applies 100 blocks, asserting the reader **never** observes a partial state — the tip it reads always has all its data present."
  **Verify:** `cargo test -p zavion-storage --release concurrent_reads`
  This is what MVCC snapshot isolation buys you, demonstrated rather than assumed.

- [ ] **12.11** Load a chain from disk.
  **Ask Claude:** "Add `zavion node --datadir <path>` that opens or creates the database, writes genesis if empty, and prints the tip height and hash on startup."
  **Verify:** mine 100 blocks, kill the process, restart, and confirm it resumes at height 100.

- [ ] **12.12** Storage benchmarks.
  **Ask Claude:** "Add criterion benchmarks for block write, block read by hash, account read, and canonical-hash-by-height. Record the baseline numbers in `docs/LEARNING-LOG.md`."
  You cannot detect a performance regression you never measured.

- [ ] **12.13** Session quiz.
  **Ask Claude:** "Quiz me on storage: atomicity, the commit point, MVCC, schema versioning, and undo logs. 8 questions, strict."

- [ ] **12.14** Commit and push.
  **Commit:** `git add -A && git commit -m "M7a: redb storage, atomic block application, tip written last" && git push origin main`

---

# Phase 13 — Undo logs and crash consistency ⭐

**Milestone M7b.** The test almost nobody writes, and the single thing that will
most distinguish you from every other "I built a blockchain" candidate.

- [ ] **13.1** Understand what you are testing for.
  **Ask Claude:** "Explain crash consistency for a blockchain node. What are the failure modes if the process is killed mid-write, mid-fsync, or between two table writes? What exactly must be true after **every** possible kill point?"
  **Explain:** state the invariant in one sentence before you write any code.

- [ ] **13.2** The subprocess harness.
  **Ask Claude:** "Build a test harness that spawns the node in a subprocess with a fixed datadir, feeds it N blocks, and can kill it at an arbitrary point. On Windows use `TerminateProcess` semantics via `Child::kill` — document that it is a hard kill with no cleanup, which is the point."

- [ ] **13.3** Randomised kill points.
  **Ask Claude:** "Make the kill point randomised but **seeded**: kill after a random number of milliseconds within the block-application window, so the seed reproduces the exact scenario."
  **Explain:** why must the kill point be seeded rather than merely random?

- [ ] **13.4** The consistency assertions.
  **Ask Claude:** "After each restart assert: (1) the database opens without error, (2) the tip is a valid block hash present in the block table, (3) the state root at the tip recomputes correctly, (4) no partial block exists, (5) the height index is contiguous from genesis to tip."

- [ ] **13.5** 🏆 The challenge: 500 iterations.
  **Ask Claude:** "Run the full crash-consistency loop 500 times with seeds 0..500, reporting any seed that fails. Make it a `--ignored` test so CI does not run it on every push, plus a nightly CI job that does."
  **Verify:** `cargo test -p zavion-storage --release --ignored crash_consistency -- --nocapture`
  **Expect failures on the first run.** That is the test working. Fix them.

- [ ] **13.6** Fix what it finds, permanently.
  **Ask Claude:** "For each failing seed: diagnose it, fix the ordering or the transaction boundary, and add a targeted unit test reproducing that specific corruption without needing the full harness."

- [ ] **13.7** Break it on purpose.
  **Ask Claude:** "Temporarily move the tip write to **first** in `apply_block_atomic`. Run the crash loop and show me how quickly it fails and what the corruption looks like."
  **Verify:** it fails fast, then `git checkout .`
  This is the moment the tip-last rule stops being a rule you were told and becomes a rule you have seen.

- [ ] **13.8** Torn writes and fsync.
  **Ask Claude:** "Explain what redb guarantees about durability and what it delegates to the OS. What does `fsync` actually promise on Windows vs Linux, and where in our write path does it happen?"
  Log anything unclear in `docs/CONFUSION-LOG.md`.

- [ ] **13.9** Recovery reporting.
  **Ask Claude:** "On startup, if the last shutdown was unclean, log at WARN with the tip height, the hash, and how many blocks were lost relative to the highest block present but not committed."
  **Explain:** why is a *lost* block on restart correct behaviour and not data loss?

- [ ] **13.10** Write it up — this is portfolio material.
  **Ask Claude:** "Create `docs/07-crash-consistency.md` with section headings and the results table only: the harness design, the invariants, the seeds that failed, and the bugs found. Leave the prose for me."
  Then write it. *"I SIGKILLed my node 500 times at random points and proved it always restarts at a valid tip"* is a story almost nobody else has.

- [ ] **13.11** Read redb.
  Open `cberner/redb` and read the B-tree and MVCC implementation. It is genuinely readable, and you now know exactly what you are looking for. Also *Designing Data-Intensive Applications* chapter 3.

- [ ] **13.12** The M7 quiz — the gate.
  **Ask Claude:** "Quiz me on storage and crash consistency. 10 questions, strict, no answers first. This is a milestone gate."
  **Score 8+ to continue.**

- [ ] **13.13** Commit and push.
  **Commit:** `git add -A && git commit -m "M7b: crash consistency — 500 SIGKILL iterations, always valid tip ⭐" && git push origin main`

---

# Phase 14 — The mempool and the fee market

**Milestone M8.** The most adversarial data structure in the node. It accepts
unauthenticated data from strangers and must stay bounded no matter what they
send. Every other component gets data that has already passed some check. This
one *is* the check.

- [ ] **14.1** Understand the structure before building it.
  **Ask Claude:** "Explain the mempool as per-account nonce-ordered queues plus a global priority index by effective fee rate. Explain pending vs queued, why a nonce gap makes everything after it unincludable, and why the queued set must be capped hard. Draw it."
  **Explain:** Alice has nonce 5 on chain and submits 6, 7, 9, 10. Which are pending, which are queued, and why?

- [ ] **14.2** Create the crate.
  **Ask Claude:** "Create `crates/zavion-mempool` depending on primitives, codec, crypto, types and state. Add to workspace."

- [ ] **14.3** The `TxPool` trait first.
  **Ask Claude:** "Define `TxPool { add, best(gas_limit), remove_included, readmit, status }` and a trivial fake before the real implementation."

- [ ] **14.4** Admission policy.
  **Ask Claude:** "Implement `add`: decode canonically, verify the signature with `verify_strict`, check `chain_id`, check `valid_until`, check the nonce is not below the account's current nonce, check the balance covers `value + gas_limit * max_fee`, and check `max_fee >= base_fee`. Reject with a **specific** typed reason for each."
  **Explain:** why check the cheap things before the expensive signature verification?

- [ ] **14.5** Per-account queues.
  **Ask Claude:** "Implement per-account nonce-ordered queues with a hard cap on queued transactions per account and a hard global cap. Test that exceeding either cap evicts by the documented policy and never grows unbounded."

- [ ] **14.6** The global priority index.
  **Ask Claude:** "Implement a fee-rate-ordered index over *pending* transactions only, and `best(gas_limit)` returning a fee-optimal, nonce-valid selection that fits the gas limit."
  **Verify:** `cargo test -p zavion-mempool best_selection`

- [ ] **14.7** Prove selection is actually optimal.
  **Ask Claude:** "Write a test that, for small cases, brute-forces the truly fee-optimal nonce-valid selection and asserts `best()` matches it. Use small enough inputs that exhaustive search is feasible."
  Do not merely assert "it looks fee-ordered". Prove it against a brute-force oracle.

- [ ] **14.8** Replace-by-fee.
  **Ask Claude:** "Implement RBF requiring a minimum fee bump of 12.5%. Test that a smaller bump is rejected, and explain in the test comment how an attacker spams the network for free if there is no minimum bump."
  **Explain:** why does the bump have to be a *percentage* rather than a flat amount?

- [ ] **14.9** Eviction under pressure.
  **Ask Claude:** "Implement eviction by **fee rate**, never by arrival time. Test that under memory pressure the surviving set is the highest-fee set, and that a newly arrived high-fee transaction can evict a low-fee one."
  **Explain:** what attack does arrival-time eviction enable?

- [ ] **14.10** Incremental revalidation on a new block.
  **Ask Claude:** "On a new block: remove included transactions, promote queued to pending where nonce gaps closed, and re-check affordability against the **new base fee** — incrementally, never by revalidating the whole pool."
  **Explain:** why can a transaction that was valid at block N be invalid at N+1 even though nothing about it changed?

- [ ] **14.11** 🏆 The challenge: the spam test.
  **Ask Claude:** "Spam the mempool with 100,000 transactions from 1000 accounts including nonce gaps, replacements, underpriced transactions and duplicates. Assert: memory stays under a hard bound, `best()` is still fee-optimal, and the operation completes in reasonable time. Report peak memory."
  **Verify:** `cargo test -p zavion-mempool --release spam_100k -- --nocapture`

- [ ] **14.12** Fee estimation.
  **Ask Claude:** "Implement `estimate_fee(target_blocks)` from recent block inclusion data, returning percentile-based estimates. Test against a simulated block history."

- [ ] **14.13** Understand MEV.
  **Ask Claude:** "Explain MEV: what it is, how mempool ordering creates it, what sandwiching and frontrunning look like concretely, and what Flashbots changed. Then explain Solana's choice to have **no mempool at all** and what it trades away."
  **Explain:** be able to argue both sides. This comes up in interviews constantly.

- [ ] **14.14** Read the best one.
  Open `paradigmxyz/reth` → `crates/transaction-pool`. It is the best-documented mempool in the industry by a wide margin. Note the differences from yours.

- [ ] **14.15** Session quiz.
  **Ask Claude:** "Quiz me on the mempool: admission, pending vs queued, RBF, eviction, MEV. 10 questions, strict."

- [ ] **14.16** Commit and push.
  **Commit:** `git add -A && git commit -m "M8: mempool — bounded under 100k tx spam, provably fee-optimal selection" && git push origin main`

---

# Phase 15 — P2P transport and the Noise handshake

**Milestone M9a. ⚠️ Danger zone #1.**

> This is where hobby chains die. Bugs stop being reproducible. A passing test
> means *"it worked that time"*, not *"it works"*. Budget emotional energy, not
> just hours.
>
> **Do Phase 17's simulator work early if you start drowning here.** The
> deterministic simulator is what converts unreproducible bugs into ordinary ones,
> and it is listed after this phase only because it needs something to simulate.

- [ ] **15.1** Study before building.
  Read the `Networking` and `Distributed Systems` notes in your vault first. Then:
  **Ask Claude:** "Explain the readiness model (epoll/kqueue) vs the completion model (IOCP), what `tokio` abstracts over both, and what that means for me on Windows specifically."

- [ ] **15.2** Create the P2P crate.
  **Ask Claude:** "Create `crates/zavion-p2p` with `tokio` and `snow`. Add to workspace. Flag any GNU-toolchain issues with `tokio`'s Windows backend immediately."
  **Verify:** `cargo build --workspace` — if this fails on the toolchain, stop and solve it now, not at 2am in Phase 16.

- [ ] **15.3** Message framing.
  **Ask Claude:** "Implement the wire frame: `magic(4) | length(4) | checksum(4) | payload`. The length must be checked against `MAX_MESSAGE_SIZE` **before** allocating anything — the same allocation-bomb defence as `zavion-codec::Reader::checked_len`."
  **Explain:** you have now defended this bug class twice, at two layers. Why does it reappear?

- [ ] **15.4** Adversarial framing tests.
  **Ask Claude:** "Adversarial tests: length claiming 4 GB, length of 0, wrong magic, wrong checksum, a frame split across 50 TCP reads, two frames in one read, and a frame that arrives one byte per second."
  **Verify:** `cargo test -p zavion-p2p framing`
  That last one is slowloris. It must time out, not hang.

- [ ] **15.5** Timeouts everywhere.
  **Ask Claude:** "Add read and write timeouts to every socket operation with no exceptions, and a test that a peer sending one byte per second is disconnected. Document the timeout constants in one place."

- [ ] **15.6** The message protocol.
  **Ask Claude:** "Define the P2P message enum: `Version`, `VerAck`, `Ping`, `Pong`, `GetHeaders`, `Headers`, `GetBlocks`, `Block`, `InvTx`, `GetTx`, `Tx`, `GetAddr`, `Addr`. Canonical encoding for all of them, with per-message size caps."

- [ ] **15.7** Understand Noise XX.
  **Ask Claude:** "Explain the Noise XX handshake message by message: `-> e`, `<- e, ee, s, es`, `-> s, se`. What does each token do, what does the handshake prove at the end, and — importantly — what does it **not** prove?"
  **Explain:** answer that last part carefully. It is the difference between authentication and authorisation.

- [ ] **15.8** Implement the handshake.
  **Ask Claude:** "Implement the Noise XX handshake with `snow`, using the node's static Ed25519-derived key as its identity. The peer's static public key **is** its node id."
  **Verify:** `cargo test -p zavion-p2p handshake`

- [ ] **15.9** Handshake adversarial tests.
  **Ask Claude:** "Tests: a peer that sends garbage during the handshake is dropped; a peer that stalls mid-handshake times out; a peer claiming a different genesis hash is rejected **before** the handshake completes; a replayed handshake fails."
  **Explain:** why check the genesis hash first? (One comparison, and it is the cheapest possible network-partition check.)

- [ ] **15.10** Version negotiation.
  **Ask Claude:** "Implement protocol version negotiation in the `Version` message with a minimum supported version, and a test that an old peer is rejected cleanly with a reason rather than by mysterious failure later."

- [ ] **15.11** The connection actor.
  **Ask Claude:** "Implement a per-peer `tokio` task owning the socket, with a **bounded** outbound channel. When the channel is full, disconnect the peer rather than buffering. Test that a slow peer cannot grow our memory."
  **Explain:** why disconnect rather than buffer? What is the failure mode of buffering?

- [ ] **15.12** Two nodes, one connection.
  **Ask Claude:** "Write an integration test that starts two in-process nodes, connects them over real TCP on localhost, completes the handshake, exchanges pings, and cleanly shuts down."
  **Verify:** `cargo test -p zavion-p2p --test two_nodes`

- [ ] **15.13** Fuzz the frames.
  **Ask Claude:** "Add a fuzz target feeding arbitrary bytes into the frame decoder and the message decoder. Never panic, never allocate unboundedly, never hang."
  **Verify:** `cargo fuzz run p2p_frame -- -max_total_time=900`

- [ ] **15.14** Session quiz.
  **Ask Claude:** "Quiz me on framing, Noise XX, and what a handshake does and does not prove. 8 questions, strict."

- [ ] **15.15** Commit and push.
  **Commit:** `git add -A && git commit -m "M9a: P2P framing + Noise XX handshake, two nodes connect" && git push origin main`

---

# Phase 16 — Peers, gossip, and eclipse defence

**Milestone M9b.** One connection is a socket. Many connections, managed against
an adversary who chooses who you talk to, is a network.

- [ ] **16.1** Understand the eclipse attack.
  **Ask Claude:** "Explain eclipse attacks: filling a victim's peer table with attacker nodes to control its entire view of the chain. Explain why it is not a 51% attack but a 100% attack on one victim, and what it lets the attacker do. Then list the defences: subnet bucketing by /16, reserved outbound slots, preferring long-lived peers, and diversity requirements."

- [ ] **16.2** The peer table.
  **Ask Claude:** "Implement a peer table bucketed by IP /16 subnet, with hard caps per bucket and a documented eviction policy that prefers long-lived, well-behaved peers over new ones."
  **Verify:** `cargo test -p zavion-p2p peer_table`

- [ ] **16.3** Prove the eclipse defence works.
  **Ask Claude:** "Write a test connecting 50 sybil peers all from one /16 and assert that at most the bucket limit are ever retained, and that existing outbound slots are never displaced by them."
  **Explain:** why reserve *outbound* slots specifically?

- [ ] **16.4** Peer scoring.
  **Ask Claude:** "Implement peer scoring: penalties for invalid messages, invalid blocks, timeouts and protocol violations, with a ban threshold and a ban duration. Every ban must log the reason."
  **Explain:** what happens to a node with no peer scoring when one peer sends garbage forever?

- [ ] **16.5** Discovery.
  **Ask Claude:** "Implement peer discovery: seed node addresses per network, `GetAddr`/`Addr` exchange, and persistence of known-good peers to disk across restarts."

- [ ] **16.6** Understand gossip vs flooding.
  **Ask Claude:** "Explain why flooding every message to every peer is O(n²) and what gossip does instead. Cover: inventory announcements vs full payloads, dedup by hash, and why we announce first and let the peer request."

- [ ] **16.7** Transaction gossip.
  **Ask Claude:** "Implement transaction gossip: announce txids via `InvTx`, serve `GetTx`, dedup by hash with a bounded recently-seen set, and never re-announce to the peer we received from."
  **Verify:** `cargo test -p zavion-p2p tx_gossip`

- [ ] **16.8** Block announcement.
  **Ask Claude:** "Implement block announcement and fetch. Validate the header before requesting the body, so a lying peer cannot make us download garbage."
  **Explain:** why validate the header first? (It is the same insight headers-first sync is built on.)

- [ ] **16.9** Bounded everything.
  **Ask Claude:** "Audit every collection in `zavion-p2p` — peer table, seen-set, inventory queues, pending requests — and assert each has a hard bound with a test proving it. List them in a table in the crate docs."
  This audit is the difference between a node that survives a hostile network and one that OOMs on a Tuesday.

- [ ] **16.10** The Byzantine peer harness.
  **Ask Claude:** "Build a test peer that can behave badly on demand: send invalid blocks, send valid PoW with a bad state root, stall, send oversized frames, send random bytes, and announce blocks it does not have. Then assert the honest node scores it down and eventually bans it in every case."
  **Verify:** `cargo test -p zavion-p2p byzantine_peer`

- [ ] **16.11** 🏆 The challenge: 20 nodes locally.
  **Ask Claude:** "Write an integration test spawning 20 in-process nodes that discover each other from a single seed, and assert every node reaches a full peer set and every node sees a transaction gossiped from any other within N ticks."
  **Verify:** `cargo test -p zavion-p2p --release --test twenty_nodes`

- [ ] **16.12** Partition and heal.
  **Ask Claude:** "Extend the 20-node test: partition the network into two halves by refusing connections across the split, run both halves independently, then heal and assert the network reconverges on one tip."
  **Explain:** which chain wins after the heal, and by what rule?

- [ ] **16.13** Read the paper.
  Heilman et al., *Eclipse Attacks on Bitcoin's P2P Network* (2015). You will recognise every attack, because you just defended against them.

- [ ] **16.14** Session quiz.
  **Ask Claude:** "Quiz me on peer management, gossip, eclipse attacks and Sybil resistance. 10 questions, strict."

- [ ] **16.15** Commit and push.
  **Commit:** `git add -A && git commit -m "M9b: peer scoring, subnet bucketing, gossip; 20-node network partitions and heals" && git push origin main`

---

# Phase 17 — The deterministic simulator ⭐⭐ and headers-first sync

**Milestone M9c/M10a.** This phase contains the single technique that most
determines whether you finish this project.

> **The problem:** a P2P bug appears once in 500 runs and you cannot reproduce
> it, so debugging becomes guesswork.
> **The fix:** make the entire system deterministic given a seed. Then seed 7431
> always produces the identical failure, in a debugger, instantly.
>
> FoundationDB pioneered this. Sui, Aptos and TigerBeetle all use it. Almost no
> hobby blockchain project knows about it.

- [ ] **17.1** Understand the technique.
  **Ask Claude:** "Explain deterministic simulation testing. What has to be replaced — clock, network, disk, thread scheduling, hash map iteration — and with what? Explain why a single-threaded seeded executor is the point rather than a limitation."

- [ ] **17.2** The virtual clock.
  **Ask Claude:** "Create `crates/zavion-sim`. Implement a virtual clock that the simulation advances manually, and make every timeout in the node take its time from an injected clock trait rather than calling `Instant::now()` directly. Audit the whole workspace for direct time calls."
  **Verify:** `grep -rn "Instant::now\|SystemTime::now" crates/` returns only the real-clock implementation.

- [ ] **17.3** The virtual network.
  **Ask Claude:** "Implement an in-memory message bus with seeded per-link latency, seeded packet loss, and controllable partitions. Make it implement the same `Network` trait the real transport does."

- [ ] **17.4** The virtual disk.
  **Ask Claude:** "Implement an in-memory store implementing `BlockStore` with seeded fault injection: write failures, partial writes and simulated crashes at arbitrary points."

- [ ] **17.5** Eliminate every other source of nondeterminism.
  **Ask Claude:** "Audit the workspace for `HashMap`/`HashSet` iteration in any code path that affects consensus or message ordering, and replace with `BTreeMap`/`BTreeSet` or explicit sorting. Also audit for thread spawning, `rand` without a seed, and anything reading the environment."
  **Explain:** why is `HashMap` iteration order a *consensus* bug and not merely a test flake?

- [ ] **17.6** The simulation harness.
  **Ask Claude:** "Implement `Simulation::new(seed)` with `spawn_nodes(n)`, `inject_latency(range)`, `inject_partitions(prob)`, `inject_crashes(prob)`, `run_ticks(n)`, and `all_nodes_agree_on_tip()`."

- [ ] **17.7** Prove determinism itself.
  **Ask Claude:** "Write a test that runs the same seed twice and asserts a byte-identical event log. If this test is not rock solid, every other simulation result is meaningless."
  **Verify:** `cargo test -p zavion-sim determinism_of_the_simulator`
  **Do not proceed until this is green.** A nondeterministic determinism-simulator is worse than none.

- [ ] **17.8** The 10,000-seed sweep.
  **Ask Claude:** "Run 10 nodes across seeds 0..10,000 with latency 0-500ms, 5% partition chance and 1% crash chance, asserting all nodes agree on the tip at the end. Report every failing seed."
  **Verify:** `cargo test -p zavion-sim --release --ignored seed_sweep -- --nocapture`
  **Expect failures.** Each one is a real bug you would otherwise have met in production.

- [ ] **17.9** Understand headers-first sync.
  **Ask Claude:** "Explain headers-first sync: why download and verify ~100-byte headers before any bodies, why that makes a hostile peer unable to waste our bandwidth, and how body download parallelises across peers once the header chain is known."

- [ ] **17.10** Header sync.
  **Ask Claude:** "Create `crates/zavion-sync`. Implement header download from a peer with `GetHeaders`/`Headers`, validating PoW and linkage on each header as it arrives, never trusting peer-supplied heights."
  **Verify:** `cargo test -p zavion-sync headers`

- [ ] **17.11** Parallel body download.
  **Ask Claude:** "Implement parallel body download across multiple peers against the known header chain, with per-peer request limits, timeouts, retry on a different peer, and rejection of any body whose merkle root does not match its header."

- [ ] **17.12** Sync in the simulator.
  **Ask Claude:** "In the simulator: one node with 10,000 blocks, a fresh node joining, with 30% of peers lying — sending wrong bodies, wrong headers, stalling. Assert the fresh node reaches the correct tip and bans every liar."
  **Verify:** `cargo test -p zavion-sim --release sync_under_adversity`

- [ ] **17.13** Sync status.
  **Ask Claude:** "Implement sync status reporting — starting block, current block, highest block, estimated time — and log progress every 1000 blocks."

- [ ] **17.14** Commit and push.
  **Commit:** `git add -A && git commit -m "M9c/M10a: deterministic simulator (10k seeds) + headers-first sync ⭐⭐" && git push origin main`

---

# Phase 18 — Reorgs: the chain changes its mind

**Milestone M10b.** A node on a losing fork must switch cleanly. The step
everyone forgets is 18.6, and forgetting it makes transactions silently vanish —
the worst class of bug, because nobody notices until a user says their payment
disappeared.

- [ ] **18.1** Understand the algorithm.
  **Ask Claude:** "Walk me through a reorg: find the common ancestor, walk back applying undo logs, walk forward applying the new branch, and return displaced transactions to the mempool. Draw it with a concrete fork. Then tell me which of those four steps people forget and what the user-visible symptom is."

- [ ] **18.2** Common ancestor.
  **Ask Claude:** "Implement `find_common_ancestor(a, b)` walking back by height, with a bound so a malicious peer cannot make us walk to genesis. Test on forks of depth 1, 2, 50, and on chains with no common ancestor at all."
  **Explain:** what should happen when there is no common ancestor?

- [ ] **18.3** Roll back.
  **Ask Claude:** "Implement rollback to the common ancestor using persisted undo logs, one block at a time, asserting after each step that the state root matches the header at that height."
  **Verify:** `cargo test -p zavion-sync rollback`

- [ ] **18.4** Roll forward.
  **Ask Claude:** "Implement applying the new branch with full validation of every block. If any block in the new branch fails, **restore the original chain completely** and ban the peer. Test the mid-branch failure case explicitly."
  **Explain:** why is partial application the worst possible outcome here?

- [ ] **18.5** Atomicity of the whole reorg.
  **Ask Claude:** "Make the entire reorg a single storage transaction where possible, or otherwise crash-safe with a documented recovery path. Then add reorg scenarios to the Phase 13 crash-consistency harness."
  **Verify:** the crash loop still passes 500 iterations, now with reorgs injected.

- [ ] **18.6** ⚠️ Return the displaced transactions.
  **Ask Claude:** "Implement returning every transaction from the abandoned branch to the mempool via `readmit`, skipping any that appear in the new branch and any that are now invalid, logging each skip with the reason."
  **Explain:** what does a user see if this step is missing?

- [ ] **18.7** Bound the reorg depth.
  **Ask Claude:** "Refuse any reorg deeper than the maximum chosen in step 11.11. Log an ERROR with full detail and alert rather than attempting it. Test that a 10,000-block reorg attempt is refused, not attempted."

- [ ] **18.8** 🏆 The challenge: the 50-block reorg.
  **Ask Claude:** "In the simulator: two mining nodes partitioned for 50 blocks each with different transactions, then healed. Assert the higher-work chain wins, and that **every** transaction from the abandoned branch either appears in the new chain or is back in the mempool — with a test that enumerates all of them and asserts the set difference is empty."
  **Verify:** `cargo test -p zavion-sim --release fifty_block_reorg`
  That set-difference assertion is the whole point. "No transaction silently vanishes" must be a *test*, not a hope.

- [ ] **18.9** Reorgs in the seed sweep.
  **Ask Claude:** "Add the no-transaction-lost invariant to the 10,000-seed sweep so it is checked on every run, not only in the dedicated test."

- [ ] **18.10** Two real nodes.
  **Verify:** run two real nodes on localhost:
  ```bash
  zavion node --devnet --port 27717 --mine
  ```
  ```bash
  zavion node --devnet --port 27727 --peer 127.0.0.1:27717
  ```
  Confirm both reach the same tip. Kill one for ten minutes, restart it, and watch it catch up.

- [ ] **18.11** Read staged sync.
  Open `paradigmxyz/reth` → `crates/stages`. Staged sync is a genuinely great design, and you will appreciate it far more having built the naive version first.

- [ ] **18.12** The M9/M10 quiz — the gate.
  **Ask Claude:** "Quiz me on P2P, sync and reorgs. 12 questions, strict, no answers first. This is the hardest gate in the project — tell me plainly if I am not ready."
  **Score 8+/12 to continue.**

- [ ] **18.13** Commit and push. 🎉
  **Commit:** `git add -A && git commit -m "M10b: reorgs — 50-block switch, zero transactions lost" && git push origin main`

  > **You have survived the danger zone.** M9 and M10 are where most hobby chains
  > die. Yours has a deterministic simulator, a Byzantine peer harness and a
  > proof that no transaction is ever silently lost. That is genuinely rare.

---

# Phase 19 — JSON-RPC and REST

**Milestone M11a.** The milestone that makes the project **visible** — and
therefore the one that makes it a portfolio piece rather than a repository.

- [ ] **19.1** The two rules of the RPC layer.
  **Ask Claude:** "Explain the two rules: read methods must never influence consensus state, and anything unbounded needs pagination and a cost limit. For each, show me a concrete way a node dies without it."
  **Explain:** the first rule is enforced by the crate dependency graph rather than by discipline. Why does that matter?

- [ ] **19.2** ⚠️ The precision trap.
  **Ask Claude:** "Explain why every amount in every JSON response must be a **string**. Show me the arithmetic: JavaScript's safe integer limit is 2^53−1 ≈ 9.0×10^15, and our supply cap is 10^16 zeps. Then show me exactly what a browser wallet displays if we return a number."
  **Explain:** this is a great interview answer. Be able to give it in 30 seconds.

- [ ] **19.3** Decide the method prefix. **Protocol decision.**
  **Ask Claude:** "Give me the trade-off between `eth_*` method names — MetaMask and ethers.js work for free — and `zav_*` names, which are honest about being a different chain. Do not pick for me."
  **Explain:** record it in `docs/02-DESIGN-DECISIONS.md`. The recommendation in the roadmap is `zav_*` canonical with optional `eth_*` aliases later.

- [ ] **19.4** Create the RPC crate.
  **Ask Claude:** "Create `crates/zavion-rpc` with `axum`, `serde` and JSON-RPC 2.0. It may depend on consensus, storage, state, mempool and p2p — but nothing may depend on **it**. Verify the graph enforces that."

- [ ] **19.5** JSON-RPC plumbing.
  **Ask Claude:** "Implement JSON-RPC 2.0 correctly: single and batch requests, error objects with proper codes, `id` echoing including `null`, and rejection of malformed envelopes. Test against the spec's own examples."
  **Verify:** `cargo test -p zavion-rpc jsonrpc`

- [ ] **19.6** Chain and block methods.
  **Ask Claude:** "Implement `zav_chainId`, `zav_blockNumber`, `zav_getBlockByNumber`, `zav_getBlockByHash`, `zav_getBlockTransactionCount`. Support `\"latest\"` and hex heights. Amounts as strings, everywhere."

- [ ] **19.7** Account and state methods.
  **Ask Claude:** "Implement `zav_getBalance`, `zav_getTransactionCount`, `zav_getProof` returning a real merkle proof from the Phase 9 trie, and stubs for `zav_getCode` and `zav_getStorageAt` returning empty until Phase 22."

- [ ] **19.8** Transaction methods.
  **Ask Claude:** "Implement `zav_sendRawTransaction` feeding the mempool with the mempool's own rejection reason surfaced as a proper JSON-RPC error, plus `zav_getTransactionByHash` and `zav_getTransactionReceipt`."
  **Verify:** send a real signed transaction through RPC and watch it appear in a mined block.

- [ ] **19.9** Fee, mempool and network methods.
  **Ask Claude:** "Implement `zav_gasPrice`, `zav_maxPriorityFeePerGas`, `zav_feeHistory`, `txpool_status`, `net_version`, `net_peerCount`, `net_listening`, `zav_syncing`, `zav_nodeInfo`. Gate `txpool_content` behind an explicit config flag and document that it is expensive."

- [ ] **19.10** The admin namespace, locked down.
  **Ask Claude:** "Implement `admin_addPeer`, `admin_removePeer`, `admin_peers`, `admin_nodeInfo` on a **separate port bound to 127.0.0.1 only**, requiring a token, and **off by default**. Add a test that the admin methods are not reachable on the public port."
  **Explain:** Geth shipped `admin_*` and `personal_*` reachable over HTTP for years and people lost funds. Why is a separate port better than a permission check?

- [ ] **19.11** Rate limiting and cost.
  **Ask Claude:** "Implement per-IP and per-method rate limiting with different budgets for cheap and expensive methods, plus a global concurrency cap. Test that a client hammering an expensive method cannot starve cheap ones."

- [ ] **19.12** REST for humans.
  **Ask Claude:** "Implement the REST surface: `/v1/status`, `/v1/blocks` (paginated, newest first), `/v1/blocks/{hash|height}`, `/v1/blocks/{id}/transactions`, `/v1/tx/{txid}`, `/v1/address/{addr}`, `/v1/address/{addr}/transactions`, `/v1/mempool`, `/v1/peers`, `/v1/supply`, `/health`. Every list endpoint paginated with a hard cap."

- [ ] **19.13** Never leak internals.
  **Ask Claude:** "Audit every error path: no internal error, file path, or panic message is ever returned to a client. Add a test that a deliberately triggered internal failure returns a generic error while logging the detail server-side."

- [ ] **19.14** Fuzz the RPC surface.
  **Ask Claude:** "Add a fuzz target feeding arbitrary JSON into the RPC handler. Never panic, never hang, always return a well-formed JSON-RPC error."
  **Verify:** `cargo fuzz run rpc_handler -- -max_total_time=900`

- [ ] **19.15** Commit and push.
  **Commit:** `git add -A && git commit -m "M11a: JSON-RPC 2.0 + REST, rate limited, admin isolated, amounts as strings" && git push origin main`

---

# Phase 20 — WebSockets and the block explorer

**Milestone M11b.** The part you can show people. Anyone can render a table of
blocks — verifying a merkle proof in the browser is what proves you understand
what you built.

- [ ] **20.1** Subscriptions.
  **Ask Claude:** "Implement `zav_subscribe` over WebSocket for `newHeads`, `newPendingTransactions` and — Zavion-specific — `reorg`, reporting depth and the new tip. Plus `zav_unsubscribe`. Bound the per-connection queue and drop slow subscribers."
  **Explain:** Ethereum clients must *infer* reorgs by noticing a block hash changed. Why is an explicit reorg event better?

- [ ] **20.2** Subscription lifecycle tests.
  **Ask Claude:** "Test: a subscriber receives every new head in order; a slow subscriber is dropped rather than buffered unboundedly; unsubscribe stops delivery; a disconnect cleans up server-side state. Assert no task leaks after 1000 connect/disconnect cycles."

- [ ] **20.3** Scaffold the explorer.
  **Ask Claude:** "Create `explorer/` as a static single-page app — plain HTML, CSS and vanilla JS, no build step and no CDN. It talks to the REST API and the WebSocket. Keep it one file per view."
  A build toolchain here is a distraction. You are demonstrating a blockchain, not a frontend stack.

- [ ] **20.4** The block list.
  **Ask Claude:** "Build the home view: latest blocks, paginated, auto-updating over the `newHeads` subscription, showing height, hash, timestamp, transaction count and miner."

- [ ] **20.5** Block and transaction detail.
  **Ask Claude:** "Build block detail — full header with every field labelled and explained on hover — and transaction detail showing both the sighash and the txid with an explanation of why they differ."
  That hover explanation is a small thing that makes reviewers stop and read.

- [ ] **20.6** Address view.
  **Ask Claude:** "Build the address view: balance, nonce, and paginated transaction history, with amounts formatted from the string zep values into ZON without ever using floating point in the browser."
  **Explain:** why does the *browser* also need to avoid floats here?

- [ ] **20.7** 🏆 The challenge: verify a merkle proof in the browser.
  **Ask Claude:** "Implement client-side merkle proof verification in the explorer: fetch a transaction and its proof, recompute the root **in JavaScript** using the RFC 6962 tagged-node rules, and show a green tick when it matches the block header's merkle root. Include a 'tamper with the proof' button that shows it failing."
  **Verify:** open it, click the tamper button, watch it go red.
  **This is the demo you show people.** It is the light-client idea made tangible in 40 lines.

- [ ] **20.8** The live reorg view.
  **Ask Claude:** "Add a reorg banner driven by the `reorg` subscription showing depth, the abandoned blocks and the new tip, with the affected blocks visibly re-rendering."

- [ ] **20.9** Network status.
  **Ask Claude:** "Build a status view: height, peers, mempool size, sync state, hashrate, difficulty and circulating supply, updating live."

- [ ] **20.10** Serve it from the node.
  **Ask Claude:** "Serve `explorer/` as static files from the node behind a `--explorer` flag, on the RPC port, and document that it is off by default."

- [ ] **20.11** Make it survive a hostile node.
  **Ask Claude:** "Audit the explorer for XSS: every value from the API is rendered as text, never as HTML. Add a test with a transaction whose `data` field contains a script tag."
  **Explain:** why is a block explorer an XSS target when the data comes from your own chain? (Because anyone can put bytes in a transaction.)

- [ ] **20.12** Record the demo.
  Record a 60-second screen capture: blocks arriving live, opening a transaction, verifying its merkle proof, tampering with the proof, watching it fail.
  **This video goes in the README.** It is the single highest-value 60 seconds in the project so far.

- [ ] **20.13** Session quiz.
  **Ask Claude:** "Quiz me on the RPC layer, subscriptions and light clients. 8 questions, strict. Include the JSON precision question."

- [ ] **20.14** Commit and push.
  **Commit:** `git add -A && git commit -m "M11b: WebSocket subscriptions + explorer with in-browser merkle proof verification" && git push origin main`

---

# Phase 21 — 🏁 Docker testnet, metrics, chaos

**Milestone M12. This is the portfolio finish line.**

After this phase you have a real, working Layer-1: mining, P2P, sync, reorgs, an
explorer and a multi-node network you can break on purpose and watch recover.
Everything after this is because you want to build it, not because you need it.

- [ ] **21.1** The node daemon, properly.
  **Ask Claude:** "Make `zavion-node` a real daemon: TOML config file with CLI overrides, graceful shutdown on SIGINT/SIGTERM (and Ctrl-C on Windows) that finishes the in-flight block write before exiting, and structured startup logging of every effective config value."
  **Explain:** why log the *effective* config rather than the config file?

- [ ] **21.2** Structured tracing.
  **Ask Claude:** "Wire `tracing` throughout with spans for block application, sync, and per-peer work. JSON output behind a flag. Add a `--log-level` per module."

- [ ] **21.3** The six metrics that matter.
  **Ask Claude:** "Add a Prometheus endpoint on a separate port (9100) exporting: block height and lag, peer count and churn, mempool size and eviction rate, block validation time p50/p99, reorg depth histogram, and disk and memory growth."
  **Explain:** every incident you will ever debug starts with one of those six graphs. Why those six?

- [ ] **21.4** The Dockerfile.
  **Ask Claude:** "Write `deploy/Dockerfile` as a multi-stage build: a builder stage using the pinned toolchain, and a minimal runtime stage with just the binary and a non-root user. Optimise layer caching so a code change does not rebuild dependencies."
  **Verify:** `docker build -t zavion:dev -f deploy/Dockerfile .`

- [ ] **21.5** Deterministic devnet genesis.
  **Ask Claude:** "Create `deploy/genesis.devnet.json` — a deterministic genesis with a known allocation, checked into git — and make the node load genesis from a file for devnet while keeping mainnet and testnet genesis hardcoded."
  **Explain:** why is file-loaded genesis acceptable for devnet but not for mainnet?

- [ ] **21.6** The 5-node topology.
  **Ask Claude:** "Write `deploy/docker-compose.yml` with 5 nodes: one seed, two miners, two plain, all on a shared network, with the explorer and Prometheus and Grafana. Each node gets its own volume."
  **Verify:** `docker compose up` → 5 nodes producing blocks.

- [ ] **21.7** The real consensus test.
  **Ask Claude:** "Write a script that queries all 5 nodes and asserts the `state_root` is **byte-identical** at every height from genesis to tip. Run it after 1000 blocks."
  **Verify:** identical roots at every height, or you have a consensus bug.
  Same height, same state root. That is the whole test.

- [ ] **21.8** The new-node test.
  **Verify:** start a sixth node with an empty datadir against the running network. It must sync from genesis and match everyone. Time it and record the number.

- [ ] **21.9** Grafana dashboards.
  **Ask Claude:** "Create `deploy/grafana/` with provisioned dashboards for the six metrics, auto-loaded by the compose stack."
  **Verify:** open Grafana and watch the height climb.

- [ ] **21.10** 🏆 The chaos suite.
  **Ask Claude:** "Write `deploy/chaos.sh` (and a PowerShell equivalent) that: kills random nodes and restarts them, adds 500ms latency with `tc`, partitions the network with `iptables`, and sets one node's clock 3 hours ahead. After each, assert the network reconverges on one tip within a bounded time."
  **Verify:** run it. It must always reconverge.

- [ ] **21.11** The clock-skew case specifically.
  **Verify:** the node 3 hours ahead must have its blocks **rejected** by the median-of-11 rule from Phase 11, and must not be able to drag the network's difficulty.
  This is Phase 11's work paying off in a real network. Confirm it with your own eyes.

- [ ] **21.12** Record the chaos video.
  Record 60 seconds of the chaos suite running and the chain recovering — nodes dying, the partition, the reconvergence, the Grafana graphs.
  **That video is your portfolio.** More than the code, more than the README.

- [ ] **21.13** Rewrite the README for a stranger.
  **Ask Claude:** "Rewrite `README.md` for someone who has never heard of this project: what it is, the demo video, the merkle-proof demo, a `docker compose up` quick start, the architecture diagram, the design decisions table, and the real test count from an actual run."
  **Verify:** hand it to someone non-technical and ask them what the project does. If they cannot say, it is not done.

- [ ] **21.14** Full-project audit.
  **Ask Claude:** "Audit the whole workspace: every `unwrap` in a path reachable from untrusted input, every unbounded collection, every `TODO`, every `#[ignore]`d test, and every place a panic could be triggered remotely. Give me a prioritised list."
  Fix everything in the top tier before calling this milestone done.

- [ ] **21.15** The M11/M12 quiz — the gate.
  **Ask Claude:** "Quiz me on the whole system end to end — a transaction from wallet to confirmed block, across every crate. 12 questions, strict. This is the portfolio gate."

- [ ] **21.16** Commit, push, celebrate. 🏁
  **Commit:** `git add -A && git commit -m "M12: 5-node docker testnet, Prometheus + Grafana, chaos suite always reconverges 🏁" && git push origin main`

  > **You have built and operated a Layer-1 blockchain.** Mining, P2P, sync,
  > reorgs, an explorer, a 5-node network that survives partitions, latency,
  > crashes and clock skew — with a deterministic simulator and a 500-iteration
  > crash-consistency proof behind it.
  >
  > This is legitimate finish line #2, and it is the point of maximum portfolio
  > value per hour invested. Everything after here is deeper specialisation.
  > **Take a week off. Then decide whether you want the VM.**

---
---

# Phase 22 — The ZVM: a machine that runs code

**Milestone M13a. ⚠️ Danger zone #2.**

> This is a **different discipline** — language implementation, not distributed
> systems. The scope feels infinite because it genuinely is. The defence is to
> **define the opcode set up front**, so "done" is a checklist rather than a
> feeling.

- [ ] **22.1** The three hard requirements, understood before any code.
  **Ask Claude:** "Explain the three requirements for a blockchain VM in order: determinism, termination, isolation. For determinism, list everything forbidden — floats, wall-clock time, map iteration order, uninitialised memory, address-dependent behaviour — and why each one causes a chain split. For termination, explain why gas is the **answer to the halting problem** and the fee is a side effect."
  **Explain:** why can we not simply put a time limit on execution instead of gas?

- [ ] **22.2** Understand the 64-bit word decision.
  **Ask Claude:** "Explain why the EVM chose 256-bit words and what it costs on every single ADD. Then explain Zavion's choice of 64-bit words with bignum operations as precompiles. Show me the arithmetic cost difference concretely."
  **Explain:** record it in `docs/02-DESIGN-DECISIONS.md` in your own words.

- [ ] **22.3** ⚠️ Freeze the opcode set. **Do this before writing the interpreter.**
  **Ask Claude:** "Give me a complete, frozen opcode table for the ZVM: arithmetic, comparison, bitwise, stack, memory, control flow, storage, context, call, log, and system. For each: name, opcode byte, stack in/out, and a one-line description. Make it a table in `docs/13-zvm-spec.md`. This is the definition of done for the VM — nothing gets added later without a version bump."
  **Verify:** `ls docs/13-zvm-spec.md`. If it is not written down, the VM has no finish line and you will not finish it.

- [ ] **22.4** Create the crate.
  **Ask Claude:** "Create `crates/zavion-vm` depending on primitives, codec, crypto, types and state. `#![forbid(unsafe_code)]`. No `std::time`, no floats — add a lint or a test that enforces both."

- [ ] **22.5** The machine state.
  **Ask Claude:** "Implement `Machine { pc, stack: Vec<u64>, memory: Vec<u8>, gas_remaining, storage_ref, call_context }` with hard caps on stack depth (1024) and memory size, both from the spec."

- [ ] **22.6** ✋ **Write this one yourself.** The dispatch loop.
  **Ask Claude:** "Explain the fetch-decode-execute loop and how gas is charged **before** each operation, not after. Give me the signature and the tests — **do not write the loop.** I am writing it."
  **Verify:** your loop runs `PUSH 2, PUSH 3, ADD, STOP` and leaves 5 on the stack.
  This is the heart of the VM. Your hands should remember it.

- [ ] **22.7** Arithmetic and comparison opcodes.
  **Ask Claude:** "Implement the arithmetic and comparison opcodes with **wrapping** semantics defined explicitly in the spec, and division by zero returning zero rather than trapping — matching the spec exactly. Test every opcode at its boundaries."
  **Explain:** why must the VM's overflow behaviour be *defined* rather than *checked*, when the rest of the codebase uses checked arithmetic?

- [ ] **22.8** Stack and memory opcodes.
  **Ask Claude:** "Implement stack opcodes with underflow and overflow as clean reverts, never panics, and memory opcodes with gas charged **quadratically** for expansion. Test that a program trying to expand memory unboundedly runs out of gas rather than allocating."

- [ ] **22.9** Control flow with jump destination validation.
  **Ask Claude:** "Implement `JUMP`, `JUMPI` and `JUMPDEST`, with jump destinations validated by a **pre-computed** valid-destination bitmap so a jump into the middle of a PUSH's immediate data is rejected. Test that exact attack."
  **Explain:** why must jump destinations be pre-computed rather than checked at jump time?

- [ ] **22.10** Deterministic reverts.
  **Ask Claude:** "Implement `REVERT` and error handling: every failure path — out of gas, stack underflow, invalid jump, invalid opcode — produces a **defined** outcome that consumes a defined amount of gas. No panics, ever. Add a test that runs every possible single-byte opcode including undefined ones and asserts none panic."
  **Verify:** `cargo test -p zavion-vm every_opcode_byte`

- [ ] **22.11** The differential oracle.
  **Ask Claude:** "Write a second, deliberately slow and obviously-correct reference interpreter with no optimisations, and a differential test running both on thousands of random programs asserting identical final state, gas used and output."
  **Verify:** `cargo test -p zavion-vm --release differential`
  Same technique as hand-written SHA-256 vs `sha2`. It works here too.

- [ ] **22.12** Fuzz the bytecode.
  **Ask Claude:** "Fuzz target: arbitrary bytes as ZVM bytecode. Never panic, never hang, never exceed the gas limit, never allocate beyond the memory cap. Run it long."
  **Verify:** `cargo fuzz run zvm_bytecode -- -max_total_time=3600`

- [ ] **22.13** Prove determinism across runs.
  **Ask Claude:** "Test that the same program with the same input produces byte-identical state and gas across 1000 runs, across threads, and across a process restart."

- [ ] **22.14** Session quiz.
  **Ask Claude:** "Quiz me on VM determinism, gas as the halting-problem answer, and jump destination validation. 8 questions, strict."

- [ ] **22.15** Commit and push.
  **Commit:** `git add -A && git commit -m "M13a: ZVM core — frozen opcode set, differential oracle, fuzzed" && git push origin main`

---

# Phase 23 — Gas, storage, precompiles, contracts

**Milestone M13b.** Making the VM part of the chain. Gas pricing is the part
that has cost real networks emergency hard forks.

- [ ] **23.1** Understand the pricing disaster you are avoiding.
  **Ask Claude:** "Explain the 2016 Shanghai DoS attacks: which opcodes were underpriced, how the attack worked, and why it required two emergency hard forks (EIP-150 and EIP-1884). Then tell me what 'price by measurement' means in practice."
  **Explain:** why is an underpriced opcode a *denial of service* rather than merely a cheap operation?

- [ ] **23.2** Benchmark every opcode.
  **Ask Claude:** "Add criterion benchmarks measuring the real execution cost of every single opcode in isolation, on this machine, and emit a table of nanoseconds per operation."
  **Verify:** `cargo bench -p zavion-vm` → a full table.

- [ ] **23.3** Derive the gas schedule from the measurements. **Protocol decision.**
  **Ask Claude:** "Using my benchmark table, propose a gas schedule where the cost of each opcode is proportional to its measured time, normalised so the cheapest is 1. Flag any opcode where measured cost and intuition disagree. Do not just copy Ethereum's numbers — show me where mine differ and why."
  **Explain:** record the schedule and the methodology in `docs/13-zvm-spec.md`. **Never guess a gas price.**

- [ ] **23.4** Storage opcodes.
  **Ask Claude:** "Implement `SLOAD` and `SSTORE` against the account storage trie, with the cold/warm access distinction and a refund policy for clearing a slot. Price storage writes far above computation and explain why in the spec."
  **Explain:** why must persistent storage cost orders of magnitude more than computation?

- [ ] **23.5** Contract creation.
  **Ask Claude:** "Implement contract deployment: `to: None` transactions run init code whose return value becomes the contract's code. Derive the contract address deterministically from `(sender, nonce)` using the existing `Address::contract`, and test the address is reproducible."

- [ ] **23.6** Context opcodes.
  **Ask Claude:** "Implement `CALLER`, `CALLVALUE`, `ADDRESS`, `BALANCE`, `BLOCKHEIGHT`, `BLOCKTIME`, `CHAINID`, `GASREMAINING`, `CALLDATALOAD`, `CALLDATASIZE`. Note explicitly in the spec that `BLOCKTIME` is miner-influenced and must never be used as a randomness source."

- [ ] **23.7** Calls between contracts.
  **Ask Claude:** "Implement `CALL` with a call-depth limit of 1024, gas forwarding with the 63/64 rule, and **state reverting on a failed sub-call while keeping the gas spent**. Test deep nesting, reentrancy, and out-of-gas at every depth."
  **Explain:** what is reentrancy, and what happened to The DAO?

- [ ] **23.8** Logs and events.
  **Ask Claude:** "Implement `LOG0` through `LOG4` producing entries in the `Receipt`, with a bloom filter in the header for efficient filtering, and wire `zav_subscribe(\"logs\", filter)` in the RPC."

- [ ] **23.9** Precompiles.
  **Ask Claude:** "Implement precompiles at reserved addresses: `SHA256`, `ED25519_VERIFY`, `BIGADD`/`BIGMUL`/`BIGMOD` for 256-bit arithmetic, and `MERKLE_VERIFY`. Benchmark each and price it by measurement like the opcodes."

- [ ] **23.10** Wire the VM into block execution.
  **Ask Claude:** "Make `StateWriter::apply` execute contract calls through the VM, charge gas against the transaction's gas limit, and include `gas_used` in the receipt. A reverted transaction still pays for the gas it consumed and still increments the nonce."
  **Explain:** why does a *failed* transaction still increment the nonce and still cost money?

- [ ] **23.11** Metering under adversity.
  **Ask Claude:** "Write adversarial contracts: infinite loops, deep recursion, unbounded memory growth, storage write storms, and quadratic blowups. Assert each terminates by running out of gas within the block gas limit, and measure the worst-case wall-clock time for a full block."
  **Verify:** the worst case must be far below the 15-second block time. If it is not, your gas schedule is wrong.

- [ ] **23.12** 🏆 The challenge: a token in raw bytecode, by hand.
  Write a token contract — balances, transfer, approve — in **raw ZVM bytecode**, by hand, using only your opcode table.
  **Ask Claude:** "Explain the storage layout and the calling convention I need, and check my bytecode when I am stuck — but do not write it for me."
  It will be miserable for two days and then something clicks permanently. Nothing teaches an instruction set like being its compiler.

- [ ] **23.13** Deploy it and call it.
  **Verify:** deploy your hand-written bytecode to your devnet via RPC, call `transfer`, and see the balance change in the explorer.

- [ ] **23.14** Read the real thing.
  Open `bluealloy/revm` — the cleanest EVM implementation anywhere. Then skim `wasmi-labs/wasmi` for a completely different VM design. Note the differences.

- [ ] **23.15** Commit and push.
  **Commit:** `git add -A && git commit -m "M13b: gas priced by measurement, storage, calls, precompiles; token deployed in raw bytecode" && git push origin main`

---

# Phase 24 — A language: lexer, parser, AST

**Milestone M14a.** Writing contracts in something humans can read. Every arrow
in the pipeline is a separate, testable transformation — and every intermediate
form must be printable, or you have built a compiler you cannot debug.

- [ ] **24.1** Design the language before implementing it. **Protocol-level decision.**
  **Ask Claude:** "Help me design a minimal contract language. Learn from Solidity's four expensive defaults: unchecked arithmetic (overflow drains), external calls that look like local calls (The DAO, $60M), silent type coercion, and default-public visibility (Parity, $150M+). Propose the opposite defaults and write a one-page spec in `docs/14-language-spec.md`. Keep the language **small** — I need to finish it."
  **Explain:** a language is a security control. Why is that the most under-appreciated idea in smart contract engineering?

- [ ] **24.2** Freeze the grammar.
  **Ask Claude:** "Write the complete grammar in EBNF in `docs/14-language-spec.md`. Contracts, state variables with explicit visibility, functions with explicit visibility and mutability, statements, expressions with a precedence table, and types. Nothing else. This is the finish line."

- [ ] **24.3** Create the crate.
  **Ask Claude:** "Create `crates/zavion-lang` depending on `zavion-vm` only. Structure the modules as the pipeline stages: lexer, parser, ast, resolver, types, ir, codegen, abi."

- [ ] **24.4** The lexer.
  **Ask Claude:** "Implement the lexer producing tokens with source spans. Every token carries its line, column and byte range — error messages are the whole product of a compiler."
  **Verify:** `cargo test -p zavion-lang lexer`

- [ ] **24.5** Lexer errors that help.
  **Ask Claude:** "Implement error reporting with the source line, a caret under the exact span, and a suggestion. Test the messages for: unterminated string, invalid number literal, unknown character, and unterminated block comment."
  **Explain:** compare your message to `rustc`'s for the same mistake. Rust's error quality is a feature, not a nicety.

- [ ] **24.6** ✋ **Write this one yourself.** Pratt expression parsing.
  **Ask Claude:** "Explain Pratt parsing (precedence climbing) with a worked example on `a + b * c - d`. Give me the precedence table, the signatures and the tests — **do not write the parser.** I am writing it."
  **Verify:** your parser produces the right tree for every case in the precedence table.
  Pratt parsing is one of those techniques that feels like magic until you write it, and then it is obvious forever.

- [ ] **24.7** Statement and declaration parsing.
  **Ask Claude:** "Implement recursive-descent parsing for contracts, state variables, functions, blocks, `if`, `while`, `return`, `let` and assignments, building the AST."

- [ ] **24.8** Error recovery.
  **Ask Claude:** "Implement panic-mode recovery at statement boundaries so one syntax error does not cascade into fifty. Test a file with three separate errors reports exactly three."

- [ ] **24.9** Print the AST.
  **Ask Claude:** "Implement an AST pretty-printer and a `zavionc --emit ast` flag. It must round-trip: printing an AST and re-parsing it gives an identical AST."
  **Verify:** `cargo test -p zavion-lang ast_roundtrip`
  A compiler you cannot inspect mid-pipeline is a compiler you cannot debug. This is why.

- [ ] **24.10** Fuzz the parser.
  **Ask Claude:** "Fuzz target: arbitrary UTF-8 into the lexer and parser. Never panic, never hang, never recurse to stack overflow on deeply nested input. Test 10,000 nested parentheses explicitly."
  **Verify:** `cargo fuzz run parse_source -- -max_total_time=900`

- [ ] **24.11** The parser test corpus.
  **Ask Claude:** "Build a corpus in `testing/lang/` of valid programs that must parse and invalid programs that must fail with a specific error, as snapshot tests. Cover every grammar production."

- [ ] **24.12** Read *Crafting Interpreters*.
  Nystrom's book is free online. Read it **during** this phase, not after. Chapters on scanning, parsing and expressions map directly onto what you are building right now.

- [ ] **24.13** Session quiz.
  **Ask Claude:** "Quiz me on lexing, Pratt parsing, ASTs and error recovery. 8 questions, strict."

- [ ] **24.14** Commit and push.
  **Commit:** `git add -A && git commit -m "M14a: lexer + Pratt parser + AST, fuzzed, snapshot corpus" && git push origin main`

---

# Phase 25 — Types, IR, codegen, ABI

**Milestone M14b.** From a tree to bytecode that runs on your own VM.

- [ ] **25.1** The resolver.
  **Ask Claude:** "Implement name resolution: build symbol tables for contracts, state variables, functions, parameters and locals; report undefined names, duplicate definitions and shadowing with spans. Produce a resolved AST where every identifier points at its declaration."

- [ ] **25.2** The type checker.
  **Ask Claude:** "Implement type checking with **no implicit conversions at all**. Every type error names both types and the span. Test that every rejected-by-design Solidity footgun — silent widening, signed/unsigned mixing, address/integer confusion — is a type error here."
  **Explain:** what does "no implicit conversion" cost the developer, and why is it worth it in a contract language?

- [ ] **25.3** Checked arithmetic by default.
  **Ask Claude:** "Make all arithmetic overflow-checked by default, with an explicit `unchecked { }` block as the only escape hatch. Emit the check code in the generated bytecode and test that an overflow reverts."

- [ ] **25.4** External calls made obvious.
  **Ask Claude:** "Make external calls syntactically distinct — a keyword or operator that cannot be mistaken for a local call — and make any function containing one require an explicit annotation. Test that a reentrancy-shaped contract is visibly reentrancy-shaped in the source."

- [ ] **25.5** The IR.
  **Ask Claude:** "Design and implement a simple three-address IR with explicit temporaries and basic blocks. Implement `--emit ir` printing it readably."
  **Explain:** why lower to an IR at all rather than generating bytecode straight from the AST?

- [ ] **25.6** Codegen.
  **Ask Claude:** "Implement IR → ZVM bytecode: stack scheduling for temporaries, jump patching for basic blocks, function prologue/epilogue, and the storage layout for state variables. Emit the valid-jumpdest table."
  **Verify:** `cargo test -p zavion-lang codegen`

- [ ] **25.7** The end-to-end test that matters.
  **Ask Claude:** "For every program in the test corpus: compile it, run it on the ZVM, and assert the expected final state. This is the only test that proves the whole pipeline. Make failures print the source, the IR and the bytecode together."
  **Verify:** `cargo test -p zavion-lang --release end_to_end`

- [ ] **25.8** Optimisation, carefully.
  **Ask Claude:** "Implement constant folding, dead code elimination and peephole optimisation on the IR. For **each** pass, add a test that the optimised program produces identical results to the unoptimised one across the whole corpus."
  **Explain:** why is an optimiser in a contract compiler more dangerous than in an ordinary one?

- [ ] **25.9** The ABI.
  **Ask Claude:** "Design the ABI: function selectors from a domain-separated hash of the signature, argument encoding, and return encoding. Emit a JSON ABI file. Document why the selector uses domain separation."

- [ ] **25.10** The compiler binary.
  **Ask Claude:** "Build `zavionc` with `--emit ast|ir|bytecode|abi`, `--optimize`, and clear diagnostics. Add a `--explain <error-code>` flag like `rustc` has."

- [ ] **25.11** 🏆 The challenge: source to on-chain state.
  **Verify:** write a token contract in your language, compile it with `zavionc`, deploy it through RPC to your devnet, call `transfer` from the SDK, and watch the balance change in the explorer. **End to end, source file to on-chain state change.**

- [ ] **25.12** Compare against your hand-written bytecode.
  Compare the compiler's output for the token to the bytecode you wrote by hand in Phase 23. Where is yours better? Where is the compiler's?
  **Explain:** this comparison is a genuinely great interview story.

- [ ] **25.13** Read Vyper.
  Open `vyperlang/vyper` — a contract language that chose safety over features, for the same reasons you did. Note where they went further than you.

- [ ] **25.14** Commit and push.
  **Commit:** `git add -A && git commit -m "M14b: type checker, IR, codegen, ABI — source to on-chain state end to end" && git push origin main`

---

# Phase 26 — Tokens, SDK, a DApp people can use

**Milestone M15.** Making the chain usable by other people. The constraint that
matters is in step 26.13: *a stranger can use it without reading your code.*

- [ ] **26.1** Learn from ERC-20's three design errors.
  **Ask Claude:** "Explain ERC-20's three well-known flaws: the approve/transferFrom race and why setting to zero first is a workaround rather than a fix; missing return values and why `SafeERC20` had to exist; and no transfer hooks, which is why millions of dollars are permanently frozen in contracts right now. Then help me design a standard that fixes all three."

- [ ] **26.2** The fungible token standard.
  **Ask Claude:** "Write the ZRC-20 spec in `docs/15-token-standard.md` fixing all three flaws — atomic allowance changes with `increaseAllowance`/`decreaseAllowance`, mandatory return values enforced by the type system, and a receiver hook with a registry so tokens cannot be sent to contracts that cannot handle them."
  **Explain:** *"I designed a token standard that fixes three known ERC-20 flaws"* is a far better portfolio line than *"I implemented ERC-20"*. Make sure you can defend each fix.

- [ ] **26.3** Implement and test the token.
  **Ask Claude:** "Implement the reference ZRC-20 in the Zavion language with a full test suite, including a test that reproduces the approve race against a naive implementation and proves mine defeats it."

- [ ] **26.4** The NFT standard.
  **Ask Claude:** "Design and implement ZRC-721: ownership, transfer, approval and metadata, with the same three fixes applied."

- [ ] **26.5** The SDK core.
  **Ask Claude:** "Create `sdk/typescript/` — a typed client over the JSON-RPC surface. Amounts as `bigint`, never `number`, everywhere, enforced by the types. Include a runtime guard that throws if a `number` is ever passed where a `bigint` is required."
  **Explain:** why is this the same bug as the JSON-string decision in Phase 19, one layer up?

- [ ] **26.6** Type generation from the ABI.
  **Ask Claude:** "Implement ABI → TypeScript type generation so a contract's methods are fully typed at the call site, with a test that a wrong argument type is a compile error."

- [ ] **26.7** Transaction building in the SDK.
  **Ask Claude:** "Implement transaction construction, sighash computation and Ed25519 signing in TypeScript, with a cross-language test asserting the TS implementation and the Rust implementation produce **byte-identical** sighashes and txids for 1000 random transactions."
  **Verify:** identical bytes, or you have two chains.
  This is differential testing across languages. It is the highest-value test in the SDK.

- [ ] **26.8** Wallet connection.
  **Ask Claude:** "Implement a browser wallet flow: keystore unlock in the browser with the Argon2id parameters from the Rust keystore, address display, balance display and transaction signing with a clear confirmation screen showing exactly what is being signed."
  **Explain:** why must the confirmation screen show the decoded transaction rather than the raw bytes? (The "malicious dApp got me to sign a transaction I thought was a message" attack.)

- [ ] **26.9** The DApp.
  **Ask Claude:** "Build a token transfer DApp: connect wallet, show balance, send tokens, show transaction status through pending → mined → confirmed, and handle every error state with a message a non-technical person understands."

- [ ] **26.10** Error states and loading states.
  **Ask Claude:** "Audit the DApp for every failure: no wallet, wrong network, insufficient balance, insufficient gas, nonce conflict, transaction reverted, node unreachable, transaction dropped from mempool. Each needs a specific, human message and a suggested action."
  This audit *is* the difference between a demo and a product.

- [ ] **26.11** SDK documentation.
  **Ask Claude:** "Write `sdk/README.md` with install, connect, read balance, send a transaction, and call a contract — each a complete copy-pasteable example that actually runs against devnet."

- [ ] **26.12** Publish the SDK.
  **Ask Claude:** "Prepare the SDK for npm publication: package.json, types, build, and a CI job that publishes on tag."
  Ask before actually publishing — a published package name is hard to take back.

- [ ] **26.13** 🏆 The challenge: hand it to a stranger.
  Give the DApp to someone who does not know what a blockchain is. Watch them use it. **Do not help them.** Write down every point where they hesitate.
  Then fix all of it. That constraint is the entire point of this milestone.

- [ ] **26.14** Session quiz.
  **Ask Claude:** "Quiz me on token standards, ABI design and the SDK's precision handling. 8 questions, strict."

- [ ] **26.15** Commit and push.
  **Commit:** `git add -A && git commit -m "M15: ZRC-20/721 fixing three ERC-20 flaws, typed SDK, DApp a stranger can use" && git push origin main`

---

# Phase 27 — Proof of Stake and BFT consensus

**Milestone M16a.** Replacing Nakamoto consensus with BFT — and understanding
that it is a **trade**, not an upgrade.

- [ ] **27.1** The single most important idea in this milestone.
  **Ask Claude:** "Explain the safety/liveness trade: PoW has probabilistic finality, an open anonymous validator set, and keeps producing blocks even when most participants are offline. BFT has deterministic finality, a known bounded validator set, and **halts** if more than a third are offline. Explain why neither is better — they fail differently."
  **Explain:** say it in one sentence: *PoW chooses liveness, BFT chooses safety.* Be able to defend both.

- [ ] **27.2** Understand nothing-at-stake.
  **Ask Claude:** "Explain the nothing-at-stake problem: under PoW, mining a fork costs electricity — a real external cost. Under naive PoS, signing every fork is free, so a rational validator signs everything and the chain never converges. Then explain how slashing re-imports the cost that PoW got from physics."

- [ ] **27.3** Choose the consensus algorithm. **The biggest protocol decision left.**
  **Ask Claude:** "Compare Tendermint/CometBFT and HotStuff for Zavion: message complexity, view changes, latency, implementation difficulty and how well-specified each is. Give me a recommendation with reasoning but do not decide for me."
  **Explain:** record the choice, the alternative, and what would make you revisit it.

- [ ] **27.4** Create the staking crate.
  **Ask Claude:** "Create `crates/zavion-staking` depending on consensus, state, types and p2p. Add to workspace."

- [ ] **27.5** Validators and stake.
  **Ask Claude:** "Implement validator registration, bonding, unbonding with a delay, and the validator set as consensus state committed to in the block header. Test that the set is deterministic from state at every height."
  **Explain:** why must the unbonding delay exceed the window in which slashable evidence can be submitted?

- [ ] **27.6** Epochs.
  **Ask Claude:** "Implement epochs: the validator set is frozen for the duration of an epoch and computed from state at the epoch boundary. Test that the set at height H is identical on every node."

- [ ] **27.7** Deterministic proposer selection.
  **Ask Claude:** "Implement stake-weighted proposer selection that is deterministic given the epoch and round, with no randomness a proposer can influence. Test the distribution matches stake weights over 100,000 rounds."
  **Explain:** what goes wrong if the proposer can influence the selection?

- [ ] **27.8** The consensus rounds.
  **Ask Claude:** "Implement the chosen algorithm's round structure — propose, prevote, precommit, commit — with the exact quorum thresholds and the locking rules that guarantee safety. Cite the paper for each rule in a comment."

- [ ] **27.9** Vote aggregation and messages.
  **Ask Claude:** "Implement vote messages with signatures, aggregation, and gossip over the existing P2P layer, with per-validator rate limits and bounded vote storage."

- [ ] **27.10** Timeouts and view changes.
  **Ask Claude:** "Implement round timeouts with exponential backoff and the view-change protocol for a failed proposer. This is where BFT implementations go subtly wrong — cite the paper for every timeout rule."

- [ ] **27.11** Safety under simulation.
  **Ask Claude:** "In the deterministic simulator: 10 validators, seeds 0..10,000, with latency, partitions, crashes and up to 3 validators offline. Assert **safety always** — no two validators ever commit conflicting blocks at the same height — and liveness whenever more than two thirds are online."
  **Verify:** `cargo test -p zavion-sim --release bft_safety`
  Phase 17's simulator is what makes this testable at all. This is the payoff.

- [ ] **27.12** Prove the halt.
  **Ask Claude:** "Write a test that takes 4 of 10 validators offline and asserts the chain **halts** rather than forking, and resumes cleanly when they return."
  **Explain:** this test asserting a *failure* is correct behaviour. Why?

- [ ] **27.13** Deterministic finality in the API.
  **Ask Claude:** "Add a `finalized` block tag to the RPC alongside `latest`, and a `zav_subscribe(\"finalized\")` subscription. Update the explorer to show finality status per block."

- [ ] **27.14** Read the papers.
  Castro & Liskov, *PBFT* (1999). Yin et al., *HotStuff* (2018). Buterin & Griffith, *Casper FFG*. Then skim `cometbft/cometbft` or `sigp/lighthouse` for the one you chose.

- [ ] **27.15** Commit and push.
  **Commit:** `git add -A && git commit -m "M16a: BFT consensus — safety across 10k simulated seeds, halts rather than forks" && git push origin main`

---

# Phase 28 — Slashing, finality, governance

**Milestone M16b.** Slashing is what makes PoS work at all. Weak subjectivity is
the honest cost, and honest engineers say so.

- [ ] **28.1** Equivocation detection.
  **Ask Claude:** "Implement detection of double-signing: two conflicting votes at the same height and round signed by the same validator. The evidence must be **verifiable by anyone** from the two signatures alone."
  **Explain:** why must the evidence be independently verifiable rather than reported by a trusted observer?

- [ ] **28.2** Evidence propagation.
  **Ask Claude:** "Implement evidence as a first-class P2P message and a transaction type, with an expiry window, dedup, and a reward for the submitter."

- [ ] **28.3** Set the slashing severity. **Protocol decision.**
  **Ask Claude:** "Help me set slashing percentages per offence class — equivocation, unavailability, invalid proposal. The constraint is that the penalty must exceed the profit from the offence. Show me the arithmetic for each, and do not choose for me."
  **Explain:** record it with the arithmetic in `docs/02-DESIGN-DECISIONS.md`.

- [ ] **28.4** Execute slashing.
  **Ask Claude:** "Implement slashing: burn the stake percentage, eject the validator, and jail them for a period. Make it a state transition that every node computes identically from the evidence."

- [ ] **28.5** 🏆 The challenge: catch a cheater.
  **Ask Claude:** "Build a Byzantine validator binary with `--evil equivocate`, `--evil withhold` and `--evil invalid-proposal`. Run a 10-validator network, make one equivocate, and prove it is slashed and ejected **automatically** with no operator intervention."
  **Verify:** run it and watch the stake disappear.

- [ ] **28.6** Correlation penalties.
  **Ask Claude:** "Implement correlated slashing: the penalty scales with how many validators committed the same offence in the same window. Explain why an isolated failure should cost less than a coordinated attack."

- [ ] **28.7** Long-range attacks, honestly.
  **Ask Claude:** "Explain long-range attacks: an attacker acquiring old validator keys after those validators have withdrawn and have nothing left to lose can rewrite history from an ancient block, and the signatures are **genuine**. Explain why there is no cryptographic defence."

- [ ] **28.8** Weak subjectivity.
  **Ask Claude:** "Implement weak subjectivity checkpoints: new nodes must be given a recent trusted checkpoint out of band, with a configurable maximum age. Refuse to sync from genesis alone beyond that age, with a clear error explaining why."
  **Explain:** write in the docs that this is a **real, permanent reduction in trustlessness** compared to PoW. Say it plainly. Engineers who hide their system's weaknesses are the ones you cannot trust.

- [ ] **28.9** Delegation.
  **Ask Claude:** "Implement delegation: stake delegated to a validator, reward distribution with a commission rate, and delegators sharing slashing losses proportionally. Test the arithmetic conserves exactly."

- [ ] **28.10** Rewards.
  **Ask Claude:** "Implement the reward schedule: issuance to validators and delegators, with the total supply cap still enforced. Property test: total supply never exceeds the cap under any sequence of rewards, slashes and burns."
  **Verify:** `cargo test -p zavion-staking --release supply_cap_invariant`

- [ ] **28.11** On-chain governance.
  **Ask Claude:** "Implement proposals, stake-weighted voting, quorum, a timelock before execution, and parameter changes applied at an epoch boundary. Test that a passed proposal changing a consensus parameter takes effect identically on every node."
  **Explain:** why must a governance-driven parameter change apply at an epoch boundary rather than immediately?

- [ ] **28.12** The transition from PoW.
  **Ask Claude:** "Design and implement the PoW → PoS transition: a fork height, the initial validator set, and how the chain switches fork-choice rules without splitting. Test the transition in the simulator across many seeds."
  This mirrors Ethereum's real history. You now understand The Merge from the inside.

- [ ] **28.13** The M16 quiz — the gate.
  **Ask Claude:** "Quiz me on PoS: safety vs liveness, nothing-at-stake, slashing, long-range attacks and weak subjectivity. 12 questions, strict. This is a milestone gate."

- [ ] **28.14** Commit and push.
  **Commit:** `git add -A && git commit -m "M16b: slashing, delegation, governance, PoW→PoS transition" && git push origin main`

---

# Phase 29 — Light client, bridge, threat model

**Milestone M17.** Scaling beyond one chain, and talking to others. Over $2.5
billion has been stolen from bridges — they are the single most attacked
component in the industry. The threat model is the deliverable here, not the code.

- [ ] **29.1** Understand the rollup spectrum.
  **Ask Claude:** "Compare state channels, optimistic rollups and ZK rollups on: who checks the work, withdrawal delay, and trust assumptions. Explain why the optimistic rollup 7-day window is not arbitrary — it is the time a fraud proof needs to be publishable **even under censorship**."

- [ ] **29.2** Understand data availability.
  **Ask Claude:** "Explain the data availability problem: why publishing a valid state root is not enough if the data behind it is withheld, and what data availability sampling does about it."
  **Explain:** why can a rollup with valid proofs still be unusable if data is withheld?

- [ ] **29.3** The light client core.
  **Ask Claude:** "Implement a light client that syncs and verifies **headers only**, verifies finality signatures from the validator set, tracks validator set changes across epochs, and verifies merkle proofs of account state against the state root."
  **Verify:** `cargo test -p zavion-light`

- [ ] **29.4** Light client under attack.
  **Ask Claude:** "Adversarial tests: a fake header chain with valid-looking signatures from a non-validator set; a valid chain missing an epoch transition; a valid proof against a wrong root; a stale but validly-signed checkpoint. All rejected."

- [ ] **29.5** The light client in the browser.
  **Ask Claude:** "Compile the light client to WASM and run it in the explorer, verifying headers and account proofs client-side. Show the verification status in the UI."
  This is the Phase 20 merkle demo, grown up. It is a genuinely impressive demo.

- [ ] **29.6** Design the bridge honestly.
  **Ask Claude:** "Design a one-way bridge from Zavion to a target chain using the light client for verification. Enumerate every trust assumption explicitly, including the ones I will be tempted to hide."

- [ ] **29.7** Lock and mint.
  **Ask Claude:** "Implement the lock contract on Zavion and the mint contract on the target, with the light client verifying Zavion's finality on the target side. Include replay protection on the mint side and a per-period volume cap."
  **Explain:** why does a bridge need a volume cap even if the cryptography is perfect?

- [ ] **29.8** Attack the bridge yourself.
  **Ask Claude:** "Write tests attempting: replaying a valid proof twice; forging a proof against a fake validator set; exploiting an epoch transition boundary; submitting a proof for a reorged block; and exceeding the volume cap. All must fail."

- [ ] **29.9** 🏆 The challenge: the threat model.
  **Ask Claude:** "Give me the section headings for `docs/17-bridge-threat-model.md`: assets at risk, trust assumptions, attacker capabilities, attack surface per component, what happens if each assumption breaks, monitoring, and the incident response plan. Headings only — I am writing the content."
  Then write it **as if you are trying to convince yourself not to deploy it.**
  Anyone can build a bridge that works. Engineers who can articulate precisely how their own system fails are the ones you want writing bridges.

- [ ] **29.10** Emergency stop.
  **Ask Claude:** "Implement a pause mechanism with a documented multi-party trigger, and a monitoring service that alerts on anomalous volume, proof failures, or unexpected validator set changes."

- [ ] **29.11** State channels, small.
  **Ask Claude:** "Implement a minimal bidirectional payment channel: open, off-chain signed updates with monotonic sequence numbers, cooperative close, and unilateral close with a dispute window. Test that a stale-state close is successfully challenged."

- [ ] **29.12** Read about the failures.
  Read the post-mortems for the Ronin, Wormhole and Nomad bridge hacks. For each, identify which of *your* assumptions would have been the one that broke.
  **Explain:** write your answers into the threat model. This turns three disasters into three defences.

- [ ] **29.13** Session quiz.
  **Ask Claude:** "Quiz me on light clients, rollups, data availability and bridge security. 10 questions, strict."

- [ ] **29.14** Commit and push.
  **Commit:** `git add -A && git commit -m "M17: WASM light client + one-way bridge + honest threat model" && git push origin main`

---

# Phase 30 — Security hardening

**Milestone M18a.** Turning a system that works into a system you would put real
money on.

- [ ] **30.1** Fuzz absolutely everything.
  **Ask Claude:** "Audit every decoder in the workspace and confirm each has a fuzz target: varint, bech32m, transaction, header, block, receipt, P2P frames, every P2P message type, ZVM bytecode, RPC JSON, keystore file, and the language source. List any that are missing and write them."
  **Verify:** run each for 4 hours. `cargo fuzz run <target> -- -max_total_time=14400`
  This is where remote crashes live. A panic in a decoder is a remote denial of service.

- [ ] **30.2** Property tests for every consensus rule.
  **Ask Claude:** "Enumerate every consensus rule in the codebase in a table, and for each, write a property test asserting it holds across randomly generated inputs. Flag any rule that cannot be expressed as a property and explain why."

- [ ] **30.3** The formal specification.
  **Ask Claude:** "Write `docs/18-consensus-spec.md`: every validation rule, numbered, in precise prose, such that a second implementer could build a compatible node from it alone. Cross-reference each rule to its code location and its test."
  **Explain:** this document is what makes your chain a *protocol* rather than a program.

- [ ] **30.4** Differential testing against the spec.
  **Ask Claude:** "For each numbered rule in the spec, verify a test exists that fails when the rule is removed. Automate the check: comment out each rule in turn and assert at least one test goes red."
  **Verify:** every rule is defended by at least one test. Any rule that is not is a rule you can silently break.

- [ ] **30.5** The full threat model.
  **Ask Claude:** "Write `docs/18-threat-model.md` covering every component: attacker capabilities, attack surface, mitigations, and residual risk. Include the attacks I have already defended — eclipse, time warp, allocation bombs, malleability, nothing-at-stake — and the ones I have not."

- [ ] **30.6** Supply chain.
  **Ask Claude:** "Run `cargo audit`, `cargo deny` and `cargo tree --duplicates`. Justify **every** dependency in a table: why it is needed, what it would take to remove, and whether it is in a consensus path. Consensus-path dependencies get a much higher bar."
  **Verify:** `cargo audit` clean, and a documented justification per crate.

- [ ] **30.7** Panic audit.
  **Ask Claude:** "Find every `unwrap`, `expect`, `panic!`, array index, and slice range in any code path reachable from untrusted input. Replace each with proper error handling or prove it unreachable with a comment and a test."
  **Verify:** add a clippy lint denying `unwrap_used` in the consensus crates.

- [ ] **30.8** Resource exhaustion.
  **Ask Claude:** "Test every resource limit under adversarial load: memory, disk, file descriptors, CPU, network bandwidth, and connection count. For each, prove the node degrades rather than dying."

- [ ] **30.9** Timing side channels.
  **Ask Claude:** "Audit for timing leaks: keystore unlock, signature verification, and any comparison of secret data. Confirm constant-time comparison is used where required and add a test measuring timing variance."

- [ ] **30.10** External review.
  Post the repository somewhere serious — r/rust, a Rust or blockchain Discord, Twitter — and ask for criticism.
  **Ask for the harshest review they will give.** Then fix what they find and thank them in the README.

- [ ] **30.11** The bug bounty.
  **Ask Claude:** "Write `SECURITY.md`: how to report a vulnerability, the response commitment, the disclosure policy, the severity classification and the bounty tiers."

- [ ] **30.12** Reproducible builds.
  **Ask Claude:** "Make the release build byte-reproducible: pinned toolchain, locked dependencies, no timestamps or paths embedded. Add CI that builds twice and diffs the binaries."
  **Verify:** two independent builds produce identical bytes.

- [ ] **30.13** Signed releases.
  **Ask Claude:** "Set up signed release artifacts with checksums published, and document the verification steps for a user in the README."

- [ ] **30.14** Commit and push.
  **Commit:** `git add -A && git commit -m "M18a: fuzzed everything, formal consensus spec, threat model, reproducible builds" && git push origin main`

---

# Phase 31 — Performance

**Milestone M18b.** Fast, but never fast *and wrong*.

- [ ] **31.1** Measure before optimising.
  **Ask Claude:** "Build a benchmark suite covering: block validation, signature verification, state root computation, database write, database read, VM execution, and full block application. Record baselines in `docs/LEARNING-LOG.md`."
  **Verify:** `cargo bench --workspace`
  Every optimisation from here must be justified against these numbers.

- [ ] **31.2** Profile.
  **Ask Claude:** "Profile a 10,000-block sync with `cargo flamegraph` and identify the top five time consumers. Do not guess — show me the flamegraph."

- [ ] **31.3** Parallel signature verification.
  **Ask Claude:** "Signature verification is embarrassingly parallel. Parallelise it across a rayon pool with a **deterministic** result — verification order must not affect the outcome. Measure the speedup and add a test that the result is identical to sequential verification for 10,000 blocks."
  **Explain:** which parts of block validation can be parallelised and which absolutely cannot?

- [ ] **31.4** Batch verification.
  **Ask Claude:** "Implement Ed25519 batch verification for whole blocks, with a fallback to individual verification to identify **which** signature failed. Benchmark both and document the crossover point."

- [ ] **31.5** State access optimisation.
  **Ask Claude:** "Add a bounded LRU cache in front of account reads with correct invalidation on write and on reorg. Add a test that the cache can never serve stale data across a reorg."
  A cache bug in state access is a consensus bug. Test it accordingly.

- [ ] **31.6** Database tuning.
  **Ask Claude:** "Tune redb: page size, cache size, and write batching. Measure each change against the baseline and keep only what actually helps. Document what did not help and why."

- [ ] **31.7** Encoding hot paths.
  **Ask Claude:** "Profile the codec. Optimise the hot paths — pre-sized buffers, avoiding intermediate allocations — **without weakening any canonicity check**. Re-run the full canonical test suite and the fuzzers after."
  **Verify:** all canonicity tests still green, fuzzers still clean. Speed must never cost correctness here.

- [ ] **31.8** Sync performance.
  **Ask Claude:** "Optimise initial sync: pipelining, larger batches, parallel body fetch tuning. Measure blocks-per-second for a 100,000-block sync before and after."

- [ ] **31.9** Memory profiling.
  **Ask Claude:** "Profile memory over a 24-hour devnet run. Identify anything that grows without bound and fix it. Report peak and steady-state usage."
  **Verify:** run a node for 24 hours and graph memory. Flat is the only acceptable shape.

- [ ] **31.10** Regression gates in CI.
  **Ask Claude:** "Add a CI job that runs the benchmark suite and **fails** if any benchmark regresses more than 10% against the recorded baseline."
  A benchmark nobody runs is a benchmark that will not catch anything.

- [ ] **31.11** Load test the RPC.
  **Ask Claude:** "Load test the RPC layer: concurrent connections, request rate, and mixed cheap/expensive methods. Find the breaking point and confirm rate limiting engages before the node degrades."

- [ ] **31.12** Commit and push.
  **Commit:** `git add -A && git commit -m "M18b: parallel verification, batch signatures, tuned storage, CI regression gates" && git push origin main`

---

# Phase 32 — Mainnet

**Milestone M18c.** The last phase. "Rehearsed" is the load-bearing word.

- [ ] **32.1** Operator documentation.
  **Ask Claude:** "Write `docs/OPERATIONS.md`: hardware requirements, installation, configuration reference with every option, monitoring setup, backup and restore, upgrade procedure, and troubleshooting for the ten most likely problems."

- [ ] **32.2** Incident runbooks.
  **Ask Claude:** "Write runbooks in `docs/runbooks/` for: chain halt, deep reorg, consensus split, node OOM, disk full, peer flood, RPC overload, and a critical vulnerability disclosure. Each with detection, diagnosis, mitigation and recovery steps."

- [ ] **32.3** The emergency fork procedure.
  **Ask Claude:** "Write the emergency hard-fork procedure: decision criteria, communication plan, code path, coordination with node operators, and rollback. Be specific about who decides and how it is announced."

- [ ] **32.4** ⚠️ **Rehearse it.**
  Run the emergency fork procedure on your testnet, end to end, with a stopwatch. Then fix everything the rehearsal exposed.
  Every chain has a fork procedure written down. Almost none have practised it. **The first time you execute it should not be during the incident.**

- [ ] **32.5** Seed infrastructure.
  **Ask Claude:** "Set up DNS seeds and seed nodes on real infrastructure across at least three providers and three regions, with monitoring and automatic restart. Document the topology."

- [ ] **32.6** The genesis ceremony.
  **Ask Claude:** "Design the mainnet genesis ceremony: how the genesis file is produced, who witnesses it, how it is published, and how anyone can independently reproduce the genesis hash from the published inputs."
  **Explain:** why must genesis be independently reproducible by a stranger?

- [ ] **32.7** Key custody.
  **Ask Claude:** "Document key custody: release signing keys, seed node keys, and any privileged governance keys — where they live, who has access, the rotation policy and the compromise procedure."
  Do **not** put any real key material in the repository, ever, under any circumstance.

- [ ] **32.8** Public testnet launch.
  **Ask Claude:** "Prepare the public testnet launch: binaries for Linux/macOS/Windows, a faucet, documentation, a Discord or forum, and a getting-started guide someone can follow in 10 minutes."

- [ ] **32.9** 🏆 The final challenge: pay people to break it.
  Run a public incentivised testnet. Publish the bounty tiers. Invite people to attack it. **Run it for months.**
  This is the only real audit. Everything before it is your own opinion of your own code.

- [ ] **32.10** Fix what they find.
  **Ask Claude:** "For every reported issue: reproduce it, write a failing test, fix it, verify, and publish a post-mortem. Maintain a public disclosure log."

- [ ] **32.11** The launch checklist.
  - [ ] Reproducible builds
  - [ ] Signed releases
  - [ ] Emergency fork procedure documented **and rehearsed**
  - [ ] Monitoring and alerting live
  - [ ] Bug bounty running
  - [ ] Seed node infrastructure across regions
  - [ ] Months of adversarial public testnet survived
  - [ ] Every runbook rehearsed at least once
  - [ ] An independent implementer has read the consensus spec and asked questions

- [ ] **32.12** Decide honestly whether to launch mainnet.
  **Ask Claude:** "Given everything in the launch checklist and the testnet results, give me an honest assessment of whether this chain is ready for real money. Be harsh. Tell me what you would not put your own money behind."
  A chain that is not ready and does not launch is a success. A chain that launches and loses funds is not.

- [ ] **32.13** Write the retrospective.
  Write `docs/RETROSPECTIVE.md` in your own words: what you built, what took longest, what you got wrong, what you would do differently, and what you learned. All of it, honestly, including the parts that make you look bad.
  This is the most valuable document in the repository for anyone reading it — and for you.

- [ ] **32.14** Final commit and push. 🎓
  **Commit:** `git add -A && git commit -m "M18c: operations, rehearsed emergency procedures, public testnet, retrospective 🎓" && git push origin main`

---
---

# What you will have built

From nothing:

- a cryptographic core with hand-written SHA-256 and RFC 6962 merkle trees
- canonical consensus serialization with no ambiguity anywhere
- an HD wallet with 24-word backup
- **both** ledger models, so the choice is defended and not assumed
- proof of work with correct difficulty adjustment and timestamp defences
- a crash-safe database proven across 500 random kill points
- a mempool that stays bounded under 100,000-transaction spam
- an authenticated P2P network that survives eclipse attempts and partitions
- headers-first sync with reorgs that never silently lose a transaction
- a deterministic simulator that makes distributed bugs reproducible
- a virtual machine with gas priced by measurement
- a language and compiler whose defaults are security controls
- proof of stake with slashing, delegation and governance
- a light client, a bridge, and an honest account of how the bridge could be robbed

That is roughly **five specialisms**: cryptography, distributed systems,
databases, language implementation, and security engineering.

There is no meaningful sense in which you would still be someone who "only vibe
codes". Which was the point.

---

# Appendix A — The prompts worth memorising

These five prompts do most of the work in this file. Use them constantly.

**After every generation — the single highest-value prompt in the project:**
> "You used X here. What is the obvious or naive approach a beginner would use
> instead, and what specifically goes wrong with it in a blockchain?"

**After every feature:**
> "Now write the tests that would catch a *subtly wrong* version of this — not
> tests that confirm it works. Include the adversarial cases."

**At the end of every session:**
> "Quiz me on what we built today. 5 questions. Do not give me the answers. Mark
> my answers strictly and tell me what I actually misunderstood."

**Before any protocol decision:**
> "This is a protocol decision. Give me the options with explicit trade-offs and
> what each one costs. Do not choose for me."

**When something breaks:**
> "Do not fix it yet. First explain what the failure is telling me about my
> mental model, and what I believed that turned out to be false."

---

# Appendix B — Red flags that you are drowning

Check yourself honestly against these every Sunday.

| Flag | What it means | Fix |
|---|---|---|
| "I'll understand it later" said 3+ times about the same file | Debt is compounding | Study day. Clear `docs/CONFUSION-LOG.md`. |
| You cannot say what a crate does without opening it | The architecture has not landed | Re-read `docs/01-ARCHITECTURE.md`, draw it from memory |
| A test failed and your first move was to paste it into Claude | No mental model of the system | Read the failure for 10 minutes first, *then* paste |
| You have not run the binary in a week | Building blind | Run the node, poke it |
| Milestone "done" but the quiz not taken | The gate exists for a reason | Take the quiz |
| You changed a constant to make a test pass | 🚨 **Stop.** | That is how consensus bugs are born. Understand why it failed. |

That last row is the serious one. In application code, tweaking a constant to go
green is sloppy. In consensus code it means your chain accepts blocks that other
nodes reject — and you will not find out until you have a live network and a
permanent fork.

---

# Appendix C — The weekly rhythm

Roughly 15 hours a week, split like this:

```
 Mon–Thu   ~2 hrs/day    BUILD        work the steps, ask "why this and not the obvious thing"
 Fri       ~2 hrs        BREAK IT     delete a check, watch it fail, git checkout, write one adversarial test
 Sat       ~3 hrs        STUDY        concept notes, clear the confusion log, one paper
 Sun       ~2 hrs        CONSOLIDATE  quiz yourself, write the milestone up in your own words, commit
```

The Sunday write-up is the highest-leverage two hours of your week. Explaining
something in your own words is the only reliable test of understanding, and it
doubles as portfolio content and interview preparation.

---

**Related:** [`00-MASTER-ROADMAP.md`](00-MASTER-ROADMAP.md) ·
[`01-ARCHITECTURE.md`](01-ARCHITECTURE.md) ·
[`02-DESIGN-DECISIONS.md`](02-DESIGN-DECISIONS.md) ·
[`LEARNING-LOG.md`](LEARNING-LOG.md) ·
[`CONFUSION-LOG.md`](CONFUSION-LOG.md)


