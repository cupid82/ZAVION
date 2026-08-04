# Zavion — Design Decisions

**Every protocol decision, the alternative we rejected, and why.**

A decision is only a decision if you can state what you gave up. This file exists
so that (a) changing something later is a *conscious act* rather than drift, and
(b) when someone asks "why Ed25519?" in an interview, the answer is not "that's
what the tutorial used."

Two tables: **settled** (changing one now means a hard fork or a rewrite) and
**pending** (not yet decided — with the milestone that forces the decision).

---

## Table 1 — Settled

| # | Decision | Choice | Rejected | Why |
|---|---|---|---|---|
| 1 | Language | **Rust** | Go, C++ | Memory safety without a GC. A node that pauses for GC misses blocks; a node with a use-after-free has a remote exploit. C++ gives the second problem, Go the first. |
| 2 | Ledger model | **Accounts** (UTXO built first as a lab, M3) | UTXO | Stateful smart contracts on UTXO require heroics — see Cardano's eUTXO. Decision is *provisional until M3*: we build UTXO before we finish choosing, so the choice is informed rather than inherited. |
| 3 | Signatures | **Ed25519** (`ed25519-dalek` v2) | secp256k1 ECDSA, BLS | Deterministic nonces — no RNG failure can leak the key (the PS3 break, the 2013 Android Bitcoin thefts). Non-malleable. 64-byte sigs, fast batch verification. BLS aggregation is tempting for PoS but pairings are slow to verify singly and the library ecosystem is thinner. |
| 4 | Signature validity | **`verify_strict` only** | `verify` | `verify` accepts small-order/non-canonical points, so *the same signature can be valid on one node and invalid on another*. That is not a bug, it is a chain split. One unambiguous definition of "valid" is worth more than compatibility with sloppy signers. |
| 5 | Hash | **SHA-256, domain-separated** (BIP-340 style tagged hashing) | BLAKE3, Keccak, untagged SHA-256 | Ubiquitous and hardware-accelerated. Tagging gives one hash function per purpose, so a leaf hash can never be reinterpreted as a node hash. BLAKE3 is faster but SHA-256 is what every auditor, every hardware wallet and every existing miner already speaks. |
| 6 | PoW hash | **double SHA-256** | single SHA-256, Equihash, RandomX | Length-extension safe. Compatible with the world's existing mining tooling, which matters the day someone other than you wants to mine. |
| 7 | Merkle tree | **RFC 6962 shape, tagged nodes** | Bitcoin's shape | Bitcoin duplicates the last node on odd levels — CVE-2012-2459, a block-invalidating DoS. Tagged leaves/nodes also close second-preimage forgery against light clients. |
| 8 | Money type | **`u64` zeps, checked arithmetic** | `u128`, `U256`, any float | 1e16 cap inside a 1.8e19 type = 1844× headroom. Ethereum's 256-bit balances make every addition a bignum op. **Floats are not a trade-off, they are a bug** — 0.1 + 0.2 ≠ 0.3 and a ledger must sum exactly. |
| 9 | Overflow policy | **`overflow-checks = true` in release** | wrapping arithmetic (Rust's release default) | A silent `u64` wrap in a balance computation mints infinite money. We would rather panic and halt the node than inflate the supply. Halting is recoverable; inflation is not. |
| 10 | Consensus serialization | **hand-written canonical codec** | serde/bincode, protobuf, JSON, RLP | All of those permit multiple byte strings per value. Identity is `H(serialize(x))`, so ambiguity means two identities for one transaction — malleability, the technical core of Mt. Gox. The rule, enforced on *decode*: exactly one encoding per value. |
| 11 | Decode limits | **every collection decode takes an explicit limit**; no blanket `impl Decode for Vec<T>` | a generic `Vec` impl | A length prefix read from the network is attacker-controlled. `Vec::with_capacity(u64::MAX)` is a one-packet OOM kill. |
| 12 | Address encoding | **bech32m, written from scratch** | Base58Check, hex, the `bech32` crate | The BCH checksum *provably* detects every ≤4-character error; Base58Check only detects errors probabilistically. Written from scratch because address encoding **is protocol**, and protocol should not be a dependency you can silently upgrade. |
| 13 | Address size | **32-byte payload** | 20 bytes (Bitcoin, Ethereum) | 160-bit addresses give only 80-bit collision resistance — uncomfortably close for a 100-year artifact. 12 more bytes buys 128-bit. |
| 14 | Serialization (RPC) | **serde + JSON** | our codec | Humans read RPC and nobody hashes it. Canonical encoding is required exactly where identity is derived, and nowhere else. |
| 15 | Database | **redb** | RocksDB, LMDB, sled | Pure Rust (no C++ toolchain — see `TOOLCHAIN.md` for how much that matters on this machine), ACID, MVCC snapshots so a block can be applied atomically while RPC reads a consistent view. sled is unmaintained; RocksDB is a 400k-line C++ dependency. Full comparison at M7. |
| 16 | Async runtime | **tokio** | async-std, smol, threads | Mature, work-stealing, abstracts epoll/kqueue/IOCP. Everything else in the ecosystem assumes it. |
| 17 | P2P | **hand-rolled TCP + Noise XX (`snow`)** | libp2p | libp2p hides exactly the concepts worth learning — and it is what libp2p uses underneath anyway. Peer identity = static key, transport is authenticated and encrypted from the first byte. |
| 18 | RPC shape | **axum + JSON-RPC 2.0** | gRPC, custom REST only | Ethereum-compatible shape means existing tooling already knows how to talk to it. REST is added alongside for humans. |
| 19 | Consensus algorithm | **PoW first, PoS later** | PoS from day one | Mirrors Ethereum's real history and teaches both. Nakamoto consensus is the foundation you must understand before BFT finality makes any sense. |
| 20 | Dependency policy | **consensus code takes dependencies only for audited cryptography** | "use a crate for it" | Every crate in a consensus path is supply-chain surface *and* a potential source of "we upgraded a patch version and the chain forked." Encoding, merkle, P2P framing and difficulty maths are written here. |
| 21 | CLI colour | **`clap` with `color` disabled** | default clap | Colour pulls anstream → anstyle-wincon → windows-sys, which needs `raw-dylib` and a working dlltool on the GNU toolchain. 8 transitive crates of supply-chain surface for output that is usually piped. |
| 22 | Toolchain | **pinned in `rust-toolchain.toml`** | whatever is installed | Reproducible consensus builds. Two nodes compiling the same source with different compilers is how a partition starts. |
| 23 | Unsafe code | **`#![forbid(unsafe_code)]` in primitives** | allow where fast | A 76-test crate that provably contains no UB is a crate an auditor can finish reading. |
| 24 | Emission schedule | **Bitcoin-style halving: 5 ZON initial, halving every 10,000,000 blocks** | smooth exponential decay · halving with tail emission | See §Emission below — the long version. Short version: `reward(height)` stays a **pure function of height**, which keeps coinbase validation free of state. |
| 25 | Mnemonic whitespace | **parse leniently, derive from the canonical form** | reject anything but single spaces · derive from the raw input string | See §Mnemonic parsing below. `from_phrase` splits on any whitespace run, then re-joins with single spaces, and `to_seed` uses *that* string. So a phrase with a double space and the clean phrase produce **one** wallet. Case is still rejected. |

### Fixed constants

These are settled and load-bearing. Changing any of them is a new network.

```
Network      Zavion Network
Coin         Zavion (ZON)
Base unit    zep                1 ZON = 100,000,000 zep (1e8)
Supply cap   100,000,000 ZON  = 10^16 zep
Block time   15 seconds (target)
Chain IDs    mainnet 7717 · testnet 7718 · devnet 7719
P2P ports    7717 / 17717 / 27717
RPC ports    7718 / 17718 / 27718
Address HRP  zon / tzon / rzon

Block reward       5 ZON = 500,000,000 zep initially      (decided Phase 0.11)
Halving interval   10,000,000 blocks ≈ 4.756 years
Total ever emitted 99,999,998.7 ZON  (cap minus 1.3 ZON of integer truncation)
```

---

## Table 2 — Pending

Each row names the milestone that **forces** the decision. Deciding earlier is
fine; arriving at that milestone without having decided is not.

| # | Open question | Forced by | Options on the table | What it costs to get wrong |
|---|---|---|---|---|
| P1 | ~~Block reward and emission curve~~ | ~~M6~~ | **DECIDED in Phase 0.11 — see row 24 and §Emission.** | |
| P2 | Accounts vs UTXO — **final** confirmation | M3 | keep accounts · switch to UTXO · hybrid | Rewrites the entire state layer if changed after M5. |
| P3 | Mnemonic + HD derivation scheme | M2 | BIP-39 + SLIP-0010 ed25519 · BIP-32 · custom | Wallet compatibility forever. A user's 24 words must derive the same keys in 10 years. |
| P4 | Transaction format and sighash algorithm | M4 | fields, ordering, what the signature commits to, replay protection via chain ID | Signature replay across networks or across transaction variants. Unfixable without a hard fork. |
| P5 | Fee model | M4/M8 | flat per-byte · EIP-1559 base fee + tip · first-price auction | Fee market UX and MEV surface. |
| P6 | Block size / gas limit | M5 | fixed byte cap · gas-metered cap · dynamic | Centralisation pressure vs throughput — the entire block-size war in one row. |
| P7 | State commitment shape | M5 | Merkle-Patricia trie · sparse merkle tree · flat hash of sorted accounts | Light-client proofs. A flat hash means no efficient inclusion proofs, ever. |
| P8 | Difficulty adjustment algorithm | M6 | Bitcoin 2016-block epochs · per-block EMA (LWMA/ASERT) | Timestamp-manipulation attacks and death-spiral behaviour after a hashrate exit. |
| P9 | Timestamp validity rules | M6 | median-of-past-11 · bounded future drift | Difficulty manipulation. |
| P10 | Fork-choice rule | M6/M10 | most cumulative work · first-seen tiebreak · GHOST | Reorg depth and finality assumptions. |
| P11 | Mempool eviction and admission policy | M8 | fee-rate floor · ancestor/descendant limits · RBF rules | DoS surface; a mempool is an unauthenticated queue anyone can fill. |
| P12 | Peer discovery | M9 | DNS seeds · hardcoded seeds · Kademlia DHT | Eclipse-attack resistance. |
| P13 | ZVM instruction set and gas schedule | M13 | stack machine (EVM-like) · register machine · WASM subset | Every contract ever deployed depends on it. Metering wrong = free DoS. |
| P14 | Contract address derivation | M13 | `H(sender ‖ nonce)` · `CREATE2`-style salt | Counterfactual deployment patterns. |
| P15 | PoS validator set, staking and slashing parameters | M16 | bond size, unbonding period, slashing fractions, committee size | Economic security. |
| P16 | Finality gadget | M16 | Tendermint-style BFT · Casper FFG overlay | Reorg guarantees and bridge safety. |
| P17 | Governance mechanism | M16 | on-chain voting · off-chain signalling · none | Who can change the rules above. |
| P18 | Light client / bridge trust model | M17 | header-chain SPV · zk proofs · committee attestation | The most common place real chains lose money. |

---

## Emission — DECIDED, Phase 0.11 (2026-08-03)

### The choice

**Bitcoin-style halving.**

```
INITIAL_BLOCK_REWARD = 500_000_000 zep   (5 ZON)
HALVING_INTERVAL     = 10_000_000 blocks (≈ 4.756 years at 15 s)

reward(height) = if era >= 29 { 0 } else { 500_000_000 >> era }
                 where era = height / 10_000_000
```

The `era >= 29` guard is not cosmetic. `500_000_000 >> 29 == 0` already, but in
Rust a shift by ≥ 64 is a panic in debug and UB-adjacent in release. A block
reward function that panics at height 640,000,000 is a scheduled network halt.

### The numbers, computed not asserted

| | |
|---|---|
| Blocks per year | 2,102,400 (15 s blocks, 365 d) |
| Halving interval | 10,000,000 blocks = **4.756 years** |
| Era 0 / 1 / 2 reward | 5 / 2.5 / 1.25 ZON |
| Eras with a nonzero reward | **29** |
| Last block paying a subsidy | 290,000,000 ≈ **year 138** |
| **Total ever emitted** | **9,999,999,870,000,000 zep = 99,999,998.7 ZON** |
| Shortfall vs the 100,000,000 cap | 130,000,000 zep = **1.3 ZON** |
| Exceeds the cap? | **No** — provably, by integer truncation |

That 1.3 ZON gap is not a rounding bug, it is the same artifact that leaves
Bitcoin at 20,999,999.9769 BTC rather than 21,000,000: each era's reward is
`floor`ed to a whole zep, and 29 floors do not sum back to the ideal geometric
series. **It is a test vector, not a defect.** `total_emission() < SUPPLY_CAP`
should be an assertion in the codebase at M6.

### Why this one — the argument to be able to make out loud

1. **`reward(height)` is a pure function of the block height.** This is the
   decisive engineering reason and it is easy to miss. The obvious smooth-decay
   implementation, `reward = (CAP − emitted) >> 24`, is elegant — one shift, and
   it *cannot* overshoot the cap because it is always a fraction of what is left
   — but it makes the reward depend on **cumulative emitted supply**, which is
   chain *state*. That means you cannot validate a coinbase from a header alone;
   you need the accumulated supply, you must roll it back correctly on every
   reorg (M10), and a light client (M17) must be handed a number it cannot
   derive. Halving needs only an integer already in the header.
2. **The alternative pure-function form is a determinism hazard.** Writing smooth
   decay as `floor(R0 · k^height)` requires fixed-point exponentiation. Floats
   are banned here for exactly this reason, and a hand-rolled fixed-point `pow`
   that rounds differently on two machines is a chain split with a very long
   fuse. Halving is a right shift. There is no way for two correct
   implementations to disagree about a right shift.
3. **It hits the settled 100,000,000 cap with round constants.** 5 ZON and
   10,000,000 blocks. No tuning constant chosen to make the arithmetic land.
4. **Tail emission was rejected because it would silently repeal the cap.**
   Option C guaranteed a permanent security budget (~105,120 ZON/yr) but supply
   crosses 100,000,000 around year 41 and inflates forever after. The cap is a
   settled constant in the README, the roadmap and this file. Repealing it is a
   decision worth making deliberately, not as a side effect of a mining schedule.
5. **The cliff objection is real but economic, not technical.** A 50% revenue cut
   every 4.756 years is genuinely rough on miners. It has also been survived four
   times by the largest PoW network in existence, and the smooth alternative buys
   its way out of that at the cost of point 1.

### What pays for security when the subsidy approaches zero

**Fees, and nothing else.** This is Bitcoin's bet and it is worth being honest
that it is *unproven* — no chain has yet operated at scale on fees alone. There
are real results suggesting a fee-only regime is less stable than a subsidised
one (Carlsten, Kalodner, Weinberg & Narayanan, *On the Instability of Bitcoin
Without the Block Reward*, CCS 2016): when a block's value comes from the fees it
collects rather than a flat subsidy, miners gain incentives to undercut and to
fork around fat blocks rather than build on them.

Three things make that acceptable here:

- **The deadline is ~138 years away**, and meaningful subsidy persists for ~50.
- **M16 changes the question entirely.** Zavion moves to Proof of Stake, where
  the security budget comes from staked capital at risk of slashing rather than
  from the subsidy. The fee-only endgame is a PoW-era problem this chain plans to
  exit before reaching.
- **Reopening it is cheap and honest.** If tail emission turns out to be right,
  it becomes a documented hard fork with a superseded row in this file — not a
  quiet edit.

### Rejected, with numbers

| Option | Initial reward | Half-life | Hits 100M cap? | Killed by |
|---|---|---|---|---|
| Smooth decay `(CAP−emitted) >> 24` | 5.96046447 ZON | 11,629,079 blocks ≈ 5.53 yr | Yes, asymptotically | Reward depends on chain state, not height |
| Halving + 0.05 ZON tail | 5 ZON | 10,000,000 blocks | **No** — crosses 100M ≈ year 41, then +0.1%/yr forever | Silently repeals a settled constant |

### ✋ In my own words — TO BE WRITTEN BY THE OWNER

> Per `BUILD-PLAN.md` step 0.11: *"If you cannot write the trade-off yourself, you
> have not made a decision — you have accepted a default."*
>
> This choice was delegated to Claude on 2026-08-03. The reasoning above is
> therefore **Claude's, not yours**, and the step is not complete until you have
> replaced this block with your own two paragraphs: why halving over smooth
> decay, and what you actually think pays for security in year 138.
>
> *(Replace this quote block. Do not delete the section above it.)*

---

## Mnemonic parsing — DECIDED BY CLAUDE, Phase 2.6 (2026-08-04)

⚠️ **This one was not brought to you before it was written.** You asked for
phase 2 built in one pass, and this decision sat inside step 2.6. It is a
wallet-format decision, so it belongs to you — the whole of it is three lines in
`Mnemonic::from_phrase`, and reversing it is cheap. Read it and either keep it
or tell me to flip it.

### The choice

`Mnemonic::from_phrase` splits the input on **any run of whitespace**, then
stores the words as indices. `phrase()` re-emits them joined by single spaces,
and `to_seed` derives from **that canonical string**, never from what the caller
passed in.

So `"army  van …"` (two spaces), `"army\tvan …"`, and `"  army van … \n"` all
parse, and all give the same seed as the clean phrase. Case is **not** tolerated:
`"Abandon"` is rejected as an unknown word.

### The trade-off

| | Kept | Cost |
|---|---|---|
| **This choice** | A phrase pasted out of a text file, an email, or a PDF still restores. Sloppy spacing can never fork a wallet, because the sloppiness is discarded before the KDF sees it. | Diverges from `python-mnemonic`, which NFKD-normalises the *raw* string and feeds that to PBKDF2. For malformed input only, our seed differs from theirs. |
| **Strict single-space** | Byte-identical behaviour with every other implementation, including on malformed input. | A user with a correct phrase and a stray newline is told their seed phrase is invalid. That is the failure mode that makes people give up on a restore. |
| **Lenient parse, raw-string seed** | Matches `python-mnemonic` exactly. | The worst of both: `"a  b"` and `"a b"` both parse and give **two different wallets**. This is the option to never pick. |

### When the divergence actually bites

Only if someone typed a *malformed* phrase into another wallet, funded it, and
then restored here. Any phrase this project generates is canonical, and any
phrase generated elsewhere is canonical, so in every ordinary path the two
implementations agree exactly — which is what the 24 official vectors confirm.

### To flip it

Reject anything that is not single-space separated: replace `split_whitespace()`
with a check that the input equals its canonical form. `untidy_whitespace_parses_to_the_same_wallet`
is the test that would need to invert.

---

## How to change something in Table 1

1. Write down what breaks. Every settled decision has code and tests depending on it.
2. Decide whether it is a **hard fork** (nodes disagree about validity) or a
   **local change** (nodes still agree). Rows 3–13 are all hard forks.
3. Move the row to a "Superseded" section here with the date and the reason.
   Never delete it — a decision log with the wrong turns removed is marketing.
