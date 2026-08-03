# CLAUDE.md

Guidance for Claude Code when working in this repository.

## What this is

**Zavion** — a production-grade Layer-1 blockchain built from first principles in
Rust, with no blockchain framework. Coin: Zavion (ZON). Base unit: zep
(1 ZON = 10⁸ zep). Supply cap: 100,000,000 ZON. 15-second target block time.

It is also a **teaching project**. The owner is learning blockchain internals by
building them. That changes what "good work" means here — see *Working agreement*.

## Documents, in the order you should reach for them

| File | What it answers |
|---|---|
| [`docs/BUILD-PLAN.md`](docs/BUILD-PLAN.md) | **What to do next.** 33 phases, 464 numbered steps. Steps are `PHASE.STEP`. |
| [`docs/00-MASTER-ROADMAP.md`](docs/00-MASTER-ROADMAP.md) | Why every decision was made. Milestone specs M0–M18. |
| [`docs/01-ARCHITECTURE.md`](docs/01-ARCHITECTURE.md) | Crate layout, dependency graph, the six-layer model. |
| [`docs/02-DESIGN-DECISIONS.md`](docs/02-DESIGN-DECISIONS.md) | Settled decisions + rejected alternatives, and what is still open. |
| [`docs/CONFUSION-LOG.md`](docs/CONFUSION-LOG.md) | What the owner has not understood yet. Check it before explaining something. |
| [`docs/LEARNING-LOG.md`](docs/LEARNING-LOG.md) | What is built, in the owner's own words. |
| [`docs/TOOLCHAIN.md`](docs/TOOLCHAIN.md) | How Rust got installed on this machine, and why it was awkward. |

If the owner says *"we are on step 12.7"*, that is `BUILD-PLAN.md`, phase 12, step 7.

## Build commands

**`cargo` is not on PATH by default on this machine** (no rustup — McAfee blocks
`rustup-init.exe`, so Rust was installed by extracting the official MSI). Either
prefix the full path or export it first:

```bash
export PATH="/d/zavion/.toolchain/extract/Rust/bin:$PATH"
```

```bash
cargo test --workspace                                              # 180 passed, 2 ignored
cargo fmt --all -- --check
cargo clippy --workspace --all-targets --all-features -- -D warnings
RUSTDOCFLAGS="-D warnings" cargo doc --workspace --no-deps
cargo run -p zavion-cli -- demo                                     # guided tour
```

CI runs exactly these four checks plus `cargo audit` — see `.github/workflows/ci.yml`.

## Current state

M0 and M1 complete. **180 tests passing, 2 ignored, 0 failed.**

```
crates/zavion-primitives/  ✅ M0   76   Hash256 · U256 · Amount · Address · bech32m · Target
crates/zavion-codec/       ✅ M0   30   canonical consensus serialization
crates/zavion-crypto/      ✅ M1   71   SHA-256 · merkle · Ed25519 · keystore
crates/zavion-cli/         ✅ M1    3   the `zavion` binary
```

Every other crate in `01-ARCHITECTURE.md` is a plan, not a directory. **Do not
create empty placeholder crates** — an empty crate is a lie about progress.

## Architecture rule

> **A crate may never depend on anything to its right** in the dependency graph.

`zavion-consensus` must never be able to see `zavion-rpc`. This is enforced by the
Cargo workspace, so an illegal dependency is a *compile error*, not a review
comment someone forgets to leave. Before adding any `[dependencies]` line, check
the graph in `01-ARCHITECTURE.md`. If it points leftward, the answer is almost
never "add the dependency" — move the shared thing down a layer, or invert the
call so the higher layer passes what the lower one needs as an argument.

## Non-negotiables

These are settled protocol decisions. Full reasoning in `02-DESIGN-DECISIONS.md`.

- **Never floats for money.** `u64` zeps, checked arithmetic, everywhere.
- **`overflow-checks = true` in release.** Halting beats inflating the supply.
- **`verify_strict`, never `verify`,** for Ed25519. One definition of valid.
- **Exactly one encoding per value.** Enforced on *decode*. Identity is
  `H(serialize(x))`, so two encodings means two identities means malleability.
- **Every collection decode takes an explicit limit.** A length prefix from the
  network is attacker-controlled; `Vec::with_capacity(huge)` is a one-packet OOM.
- **Consensus code takes dependencies only for audited cryptography.** Encoding,
  merkle, P2P framing and difficulty maths are written here, not imported.
- **No `unsafe` in `zavion-primitives`** (`#![forbid(unsafe_code)]`).

## Working agreement

1. **Never make a protocol decision without stating the trade-off and asking me
   to confirm.** A decision quietly made by a default is not a decision. If a
   choice would land in `02-DESIGN-DECISIONS.md`, it is mine to make — give me
   the options, give me what each one costs, and stop.

2. **After every feature, write adversarial tests** — tests designed to catch a
   *subtly wrong* version of the code, not to confirm the happy path. Flip a bit
   and assert rejection. Mutate an address by one character. Feed a length prefix
   of `u64::MAX`. Re-encode a value non-minimally. A test that only passes on
   correct code is worth little; a test that fails on plausibly-wrong code is the
   whole point. This is why a project this small has 180 tests.

3. **Quiz me strictly at the end of every session.** Not a recap — questions,
   with no answers supplied until I have committed to mine. If I get one wrong,
   we fix the understanding before writing more code. Log it in
   `docs/CONFUSION-LOG.md`.

4. **Never change a constant to make a test pass.** In an app that is sloppy. In
   consensus code it means my chain accepts blocks that other nodes reject, and I
   find out months later with a permanently forked network. If a test disagrees
   with a constant, one of them encodes a misunderstanding — find out which
   before touching either.

### Two more that follow from the above

5. **Explain, do not just deliver.** Working code the owner cannot defend in an
   interview has failed the actual goal. Reasoning lives in the code as comments
   explaining *why*, not *what*.

6. **When the build plan says ✋ "write this one yourself"** — give the
   explanation, the signature and the tests. **Do not write the function body.**
   Offer a hint if asked; offer the answer only if asked twice.
