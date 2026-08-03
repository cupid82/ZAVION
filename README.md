<div align="center">

# Zavion Network

**A production-grade Layer-1 blockchain, built from first principles in Rust.**

No Cosmos SDK. No Substrate. No forked codebase. Every byte explained.

`Zavion (ZON)` · `1 ZON = 100,000,000 zep` · `supply cap 100,000,000 ZON`

</div>

---

## Status

**Milestones 0 and 1 complete.** 180 tests passing.

| Crate | Tests | What it does |
|---|---:|---|
| `zavion-primitives` | 76 | `Hash256`, `U256`, `Amount`, `Address`, bech32m, difficulty targets |
| `zavion-codec` | 30 | Canonical consensus serialization |
| `zavion-crypto` | 71 | SHA-256, Merkle trees, Ed25519, encrypted keystore |
| `zavion-cli` | 3 | The `zavion` binary |

Next: **M2 — mnemonics and HD wallets.**

- **Why** every decision was made: [docs/00-MASTER-ROADMAP.md](docs/00-MASTER-ROADMAP.md) · 19 milestones, ~48 weeks
- **How** it gets built, step by step: [docs/BUILD-PLAN.md](docs/BUILD-PLAN.md) · 33 phases, 464 steps

---

## Quick start

```bash
cargo test --workspace          # 180 tests
cargo run -p zavion-cli -- demo # guided tour of everything built so far
```

Toolchain setup (Windows, no admin): [docs/TOOLCHAIN.md](docs/TOOLCHAIN.md)

### Make a wallet

```bash
# password comes from a file, never from argv — see `zavion key new --help`
echo -n "correct horse battery staple" > pw.txt

zavion key new --out wallet.json --network testnet --password-file pw.txt
zavion key inspect --file wallet.json --password-file pw.txt

zavion key sign   --file wallet.json --password-file pw.txt --text "send 10.5 ZON"
zavion key verify --pubkey <PUBKEY> --signature <SIG> --text "send 10.5 ZON"
```

### Poke at the protocol

```bash
zavion hash sha256   --text "hello"          # plain SHA-256
zavion hash sha256d  --text "hello"          # the proof-of-work hash
zavion hash tags                             # the domain-tag registry

zavion merkle root  <hash> <hash> <hash>
zavion merkle proof --index 1 <hash> <hash> <hash>

zavion target 0x1d00ffff                     # expand nBits, show expected hashes/block
zavion amount 12.5                           # parse, format, show consensus encoding
```

---

## What is actually built

**Cryptography** — SHA-256 implemented *twice*: once from scratch (to understand
it) and once via the audited `sha2` crate (to ship), with the test suite running
both against each other across every padding boundary and 2000 pseudorandom
inputs. `sha256d` is anchored against Bitcoin's real genesis merkle root.

**Domain separation** — BIP-340 style tagged hashing, so a signature over one kind
of object can never be replayed as another. Eight tags, registered in one place,
with a test proving they never collide.

**Merkle trees** — RFC 6962 shape with tagged leaves and branches. This avoids two
real Bitcoin bugs: CVE-2012-2459 (duplicate-leaf DoS) and the 64-byte-transaction
second-preimage attack against light clients.

**Signatures** — Ed25519 with `verify_strict`, always. "Ed25519" is not one
algorithm; implementations disagree at the margins, and in consensus that
disagreement is a permanent chain split. Zcash wrote ZIP-215 to pin down one
answer; we pin down the same one.

**Addresses** — bech32m written from scratch, validated against both BIP-173 and
BIP-350 vector sets, with an exhaustive test proving that **no single-character
substitution** in a 63-character address is ever accepted.

**Canonical encoding** — exactly one byte string per value, forever. Non-minimal
varints rejected, trailing bytes rejected, every collection decode bounded. This
is the property that makes `txid = H(serialize(tx))` meaningful, and its absence
is what made transaction malleability possible in Bitcoin.

**Keystore** — Argon2id + ChaCha20-Poly1305, with all KDF metadata bound into the
AEAD's associated data so an attacker cannot silently downgrade the work factor.

---

## Design decisions

Every one of these is defended at length in
[docs/00-MASTER-ROADMAP.md](docs/00-MASTER-ROADMAP.md#part-0--decisions-already-made-and-why).

| | Zavion | Bitcoin | Ethereum | Solana |
|---|---|---|---|---|
| Ledger | Accounts | UTXO | Accounts | Accounts |
| Signatures | Ed25519 | secp256k1 / Schnorr | secp256k1 | Ed25519 |
| Hash | SHA-256, tagged | SHA-256d | Keccak-256 | SHA-256 |
| Address | 32-byte hash, bech32m | 160-bit, bech32 | 160-bit, EIP-55 | raw pubkey |
| Money | `u64` zeps (1e8) | `i64` sats (1e8) | `u256` wei (1e18) | `u64` lamports (1e9) |
| Merkle | RFC 6962, tagged | pairwise + duplication | Patricia trie | — |
| Encoding | hand-written canonical | CompactSize | RLP | Borsh |

---

## Repository layout

```
crates/
  zavion-primitives/   value types — no I/O, no crypto, no async
  zavion-codec/        canonical serialization
  zavion-crypto/       hashing, merkle, signatures, keystore
  zavion-cli/          the `zavion` binary
docs/
  00-MASTER-ROADMAP.md all 19 milestones, reading list, quizzes
  BUILD-PLAN.md        33 phases, 464 executable steps with verification gates
  LEARNING-LOG.md      what was built, and where I got it wrong
  TOOLCHAIN.md         Windows setup without admin rights
```

A crate may never depend on anything below it in the graph. That makes "the RPC
layer accidentally influenced block validation" a **compile error** rather than a
subtle consensus bug — the property Bitcoin Core spent years extracting
`libbitcoinkernel` to obtain retroactively.

---

## Project rules

1. No dependency in a consensus path except audited cryptography. Encoding,
   merkle trees, difficulty maths and P2P framing are ours.
2. No `unsafe`. Every crate is `#![forbid(unsafe_code)]`.
3. No panics reachable from untrusted input — a panic in a decoder is a remote
   denial of service.
4. No floating point in anything touching money.
5. `overflow-checks = true` in release. Halting beats inflating the supply.
6. Every non-obvious decision is written down where the code lives, including the
   ones that turned out to be wrong.

---

## Licence

MIT OR Apache-2.0
