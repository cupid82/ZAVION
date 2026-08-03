# Zavion — Architecture

**How the crates fit together, and the one rule that keeps them that way.**

[`00-MASTER-ROADMAP.md`](00-MASTER-ROADMAP.md) says *what* we are building and why.
[`BUILD-PLAN.md`](BUILD-PLAN.md) says what to do next. This file says *where things
live* — the shape of the codebase you are typing into.

---

## Part 1 — The one rule

> **A crate may never depend on anything to its right.**

Everything below is an elaboration of that sentence.

It is not a style guide. It is enforced by `cargo`: if `zavion-consensus` tries to
`use zavion_rpc::…`, the build fails, because `zavion-rpc` is not in its
`[dependencies]` and adding it would create a cycle. A rule the compiler enforces
is a rule that survives a tired Friday afternoon; a rule in a CONTRIBUTING.md is a
rule until someone forgets.

**Why this specific rule, for this specific project.** Consensus is agreement on a
computation. If the code that decides *"is this block valid?"* can see the code
that serves HTTP, then one day a JSON field, a cache, a clock read, or a
`#[cfg(feature)]` in the RPC layer changes a validation outcome — on your node and
not on anyone else's. That is a chain split, and it is invisible until it has
already happened. Bitcoin Core spent years extracting `libbitcoinkernel` to buy
this property retroactively. Starting with it costs nothing.

---

## Part 2 — The six layers

Each layer may call downward. Never upward, never sideways-and-back.

```
  ┌──────────────────────────────────────────────────────────────────┐
6 │  EDGE          zavion-node · zavion-rpc · zavion-sdk · explorer  │  ports, config,
  │                                                     ▲            │  signals, humans
  ├─────────────────────────────────────────────────────┼────────────┤
5 │  NETWORK       zavion-p2p · zavion-sync             │            │  bytes over
  │                                        ▲            │            │  wires, peers
  ├────────────────────────────────────────┼────────────┼────────────┤
4 │  CONSENSUS     zavion-consensus · zavion-staking    │            │  "is this
  │                                        ▲                         │  block valid?"
  ├────────────────────────────────────────┼─────────────────────────┤
3 │  EXECUTION     zavion-state · zavion-storage · zavion-mempool    │  what the
  │                zavion-vm · zavion-lang              ▲            │  chain *does*
  ├─────────────────────────────────────────────────────┼────────────┤
2 │  DATA MODEL    zavion-types                         │            │  Transaction,
  │                                        ▲                         │  Block, Header
  ├────────────────────────────────────────┼─────────────────────────┤
1 │  ENCODING +    zavion-codec · zavion-crypto                      │  identity:
  │  CRYPTO                                ▲                         │  hash & signature
  ├────────────────────────────────────────┼─────────────────────────┤
0 │  VOCABULARY    zavion-primitives                                 │  no I/O,
  │                                                                  │  no crypto, no async
  └──────────────────────────────────────────────────────────────────┘
```

Reading it in one sentence: **primitives** give you the nouns, **codec + crypto**
give those nouns a single unforgeable identity, **types** assembles them into
transactions and blocks, **execution** says what applying one does, **consensus**
says which ones are allowed, **network** finds them, and the **edge** is the only
layer that has ever heard of a port number.

### What each layer is forbidden from knowing

| Layer | Must not contain | Because |
|---|---|---|
| 0 Vocabulary | any `unsafe`, any I/O, any crypto | it is `#![forbid(unsafe_code)]` and audit-trivial |
| 1 Encoding+crypto | ambiguity — ever two encodings of one value | identity = `H(serialize(x))`; two encodings = two identities = malleability |
| 2 Data model | validation *policy* | a `Transaction` you can build is not a transaction that is *valid* — that is layer 4's call |
| 3 Execution | fork choice | applying a block and choosing a chain are different questions |
| 4 Consensus | sockets, clocks-as-truth, config files | a validation rule that depends on the environment is a validation rule other nodes disagree with |
| 5 Network | any authority over validity | a peer is a source of *candidates*, never of *truth* |
| 6 Edge | anything the other five need | if consensus needs it, it is not edge |

---

## Part 3 — The crate graph

Arrows point **from dependent to dependency** (`A ──▶ B` = "A uses B").
Status: ✅ built · ⬜ planned, with the milestone that builds it.

```
                          ┌───────────────────────┐
                          │ zavion-primitives  ✅ │  Hash256 · U256 · Amount
                          │        (M0)           │  Address · bech32m · Target
                          └───────────▲───────────┘
                                      │
        ┌──────────────┬──────────────┼──────────────┬──────────────┐
        │              │              │              │              │
 ┌──────┴──────┐ ┌─────┴──────┐ ┌─────┴───────┐ ┌────┴───────┐      │
 │zavion-codec │ │zavion-     │ │zavion-      │ │zavion-sdk  │      │
 │     ✅ (M0) │ │crypto ✅(M1)│ │utxo-lab ⬜  │ │       ⬜   │      │
 │  canonical  │ │ SHA-256    │ │    (M3)     │ │    (M15)   │      │
 │  encode/    │ │ merkle     │ │ the ledger- │ │  client    │      │
 │  decode     │ │ Ed25519    │ │ model lab   │ │  library   │      │
 └──────▲──────┘ │ keystore   │ └─────────────┘ └────────────┘      │
        │        └─────▲──────┘                                     │
        └───────┬──────┘                              ┌─────────────┴──────┐
                │                                     │ zavion-cli      ✅ │
        ┌───────┴────────┐                            │      (M1)          │
        │ zavion-types ⬜│  Transaction · Block       │  the `zavion` bin  │
        │      (M4)      │  Header · Receipt          └────────────────────┘
        └───────▲────────┘
                │
     ┌──────────┼─────────────┬──────────────────┐
     │          │             │                  │
┌────┴─────┐ ┌──┴───────┐ ┌───┴──────┐    ┌──────┴─────┐
│zavion-   │ │zavion-   │ │zavion-   │    │zavion-vm ⬜│
│state  ⬜ │ │storage ⬜│ │mempool ⬜│    │    (M13)   │
│  (M5)    │ │  (M7)    │ │   (M8)   │    └──────▲─────┘
└────▲─────┘ └──▲───────┘ └───▲──────┘           │
     │          │             │            ┌─────┴───────┐
     └─────┬────┴─────────────┘            │zavion-lang ⬜│
           │                               │    (M14)     │
  ┌────────┴─────────┐                     └──────────────┘
  │zavion-consensus ⬜│  validation rules · PoW · difficulty
  │      (M6)         │  fork choice
  └────────▲──────────┘
           │
   ┌───────┴───────┬──────────────────┐
   │               │                  │
┌──┴────────┐ ┌────┴──────┐  ┌────────┴──────┐
│zavion-p2p │ │zavion-sync│  │zavion-staking │
│   ⬜ (M9) │ │  ⬜ (M10) │  │    ⬜ (M16)   │
└──▲────────┘ └────▲──────┘  └────────▲──────┘
   │               │                  │
   └───────┬───────┴──────────────────┘
           │
    ┌──────┴──────┐         ┌────────────────┐
    │zavion-rpc ⬜│◄────────┤ zavion-node ⬜ │  the ONLY crate that knows
    │    (M11)    │         │      (M12)     │  about config files, ports,
    └─────────────┘         └────────────────┘  signals and the filesystem
```

**Note the two crates hanging off primitives alone.** `zavion-utxo-lab` is a
teaching sandbox — it must never be reachable from consensus, so it depends on
nothing else. `zavion-sdk` stays thin on purpose: a browser wasm wallet should
link `primitives` and not drag in `redb` and `tokio`.

**`zavion-cli` is the exception that proves the rule.** It sits at the edge and may
depend on anything built so far, because nothing depends on *it*. Leaf crates are
allowed to be greedy.

---

## Part 4 — What exists today

Milestones M0 and M1 are complete: **180 tests passing, 2 ignored**, ~5,776 lines.

```
crates/
├── zavion-primitives/   ✅ M0   76 tests   hash · uint · amount · address
│                                            bech32m · target · error
├── zavion-codec/        ✅ M0   30 tests   traits · impls · varint · reader · error
├── zavion-crypto/       ✅ M1   71 tests   hash · sha256_ref · merkle
│                                            keys · signature · keystore
└── zavion-cli/          ✅ M1    3 tests   main · password
```

Everything else in the graph above is a promise, not a directory. Crates appear
when the milestone that needs them arrives — an empty crate is a lie about
progress.

---

## Part 5 — How to check you have not broken the rule

```bash
cargo tree -p zavion-crypto --depth 1     # must not list codec, types, or anything above
cargo tree --workspace --duplicates       # two versions of one crate = two behaviours
cargo test --workspace                    # 180 passed, 2 ignored, 0 failed
```

If a new `[dependencies]` line points leftward on the graph above, the answer is
almost never "add the dependency." It is: move the shared thing *down* a layer, or
invert the call so the higher layer passes what the lower one needs as an argument.
