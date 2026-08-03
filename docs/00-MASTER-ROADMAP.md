# Zavion Network — Master Roadmap

> **Mission.** Build a production-grade Layer-1 blockchain from first principles,
> in Rust, with no blockchain framework — and understand every line of it.
>
> **Coin:** Zavion · **Ticker:** ZON · **Base unit:** zep (1 ZON = 10⁸ zep)
> **Supply cap:** 100,000,000 ZON · **Addresses:** `zon1…` / `tzon1…` / `rzon1…`

**Status:** Milestone 0 and Milestone 1 are **built, tested and running.**
180 tests pass, 2 ignored. See [LEARNING-LOG.md](LEARNING-LOG.md) for what exists
today, and [01-ARCHITECTURE.md](01-ARCHITECTURE.md) for how the crates fit together.

---

## How to use this document

Each milestone is a contract. You do not move on until the **Deliverable** runs and
the **Challenge** is finished. At the end of every milestone I will quiz you, and
if an answer is wrong we fix the understanding before writing more code.

Detail here is deliberately **front-loaded**. Milestones 0–7 are specified to the
level of individual functions because you are about to build them. Milestones
8–18 give goals, key decisions, failure modes and reading — enough to steer by —
and each gets expanded into its own document (`docs/NN-<name>.md`) when we reach
it. That is sequencing, not hand-waving: writing function signatures for a
virtual machine before the ledger exists produces fiction, not a plan.

**Difficulty** is rated 1–5 🔥 for a competent programmer new to blockchains.

---

## Part 0 — Decisions already made, and why

These are settled. Each was a real fork in the road; the reasoning is recorded so
you can defend it in an interview, and so that changing it later is a conscious
act rather than a drift.

| Decision | Choice | Why not the alternative |
|---|---|---|
| Language | Rust | Memory safety without GC. A consensus node that pauses for GC is a node that misses blocks; a node with a use-after-free is a node with a remote exploit. Go's GC and C++'s footguns are both real costs here. |
| Ledger model | **Account** (UTXO built as a lab) | We are going to have smart contracts. Stateful contracts on UTXO require heroics (Cardano's eUTXO). See M3 for the full comparison — you will *build* UTXO before choosing. |
| Signatures | Ed25519 | Deterministic nonces (no catastrophic RNG failure), non-malleable, 64-byte sigs, fast batch verification. secp256k1 ECDSA's malleability was a root cause of Bitcoin's Mt. Gox saga. |
| Hash | SHA-256, domain-separated | Ubiquitous, hardware-accelerated. Tagged hashing (BIP-340 style) gives one hash function per purpose. |
| PoW hash | double SHA-256 | Length-extension safe, and compatible with the world's existing mining tooling. |
| Merkle tree | RFC 6962 shape, tagged nodes | Avoids CVE-2012-2459 (Bitcoin's duplicate-leaf DoS) and second-preimage forgery against light clients. |
| Money type | `u64` zeps, checked arithmetic | 1e16 cap in a 1.8e19 type = 1844× headroom. Ethereum's 256-bit balances made every addition a bignum op. **Never floats.** |
| Consensus serialization | Hand-written canonical codec | serde/bincode/protobuf/JSON all permit multiple encodings of one value. Identity = hash(encoding), so ambiguity = two identities = malleability. |
| Address encoding | bech32m, written from scratch | BCH checksum *provably* catches every ≤4-character error. Base58Check only catches errors probabilistically. |
| Address size | 32-byte payload | 160-bit addresses (Bitcoin, Ethereum) give only 80-bit collision resistance. 12 extra bytes buys 128-bit. |
| Database | **redb** | Pure Rust, ACID, MVCC. See M7 for the full RocksDB/LMDB/sled comparison. |
| Async runtime | tokio | Mature, work-stealing, abstracts epoll/kqueue/IOCP. |
| P2P | Hand-rolled over TCP + Noise | libp2p hides exactly the concepts worth learning. |
| Consensus | PoW first, then PoS | Mirrors Ethereum's real history and teaches both. Nakamoto consensus is the foundation you must understand before BFT makes sense. |

### Naming and constants

```
Network      Zavion Network
Coin         Zavion (ZON)
Base unit    zep            1 ZON = 100,000,000 zep
Supply cap   100,000,000 ZON = 10^16 zep
Block time   15 seconds (target)
Chain IDs    mainnet 7717 · testnet 7718 · devnet 7719
P2P ports    7717 / 17717 / 27717
RPC ports    7718 / 17718 / 27718
Address HRP  zon / tzon / rzon
```

---

## Part 1 — Tech stack, and why each piece

| Layer | Choice | Reasoning |
|---|---|---|
| Language | Rust 1.97 | See above. Also: `no_std`-capable crypto means a future WASM light client reuses the same code. |
| Hashing | `sha2` (RustCrypto) | Audited, SIMD backends. We also hand-write SHA-256 for learning and **differentially test** the two. |
| Signatures | `ed25519-dalek` v2 | The reference Rust implementation. `verify_strict` gives one unambiguous definition of validity — essential, see M1. |
| KDF | `argon2` | Memory-hard. Destroys the GPU advantage that makes PBKDF2 a poor choice for wallets. |
| AEAD | `chacha20poly1305` | Constant-time in pure software on every CPU; AES without AES-NI is slow or timing-leaky. |
| Serialization (consensus) | **ours** | Non-negotiable. See M0. |
| Serialization (RPC) | `serde` + JSON | Humans read it, nobody hashes it. |
| Database | `redb` | Pure Rust B-tree with MVCC snapshots: apply blocks atomically while RPC reads a consistent snapshot. No C++ toolchain. |
| Async | `tokio` | Industry standard. Teaches readiness (epoll) vs completion (IOCP) I/O models. |
| Transport security | `snow` (Noise XX) | Authenticated + encrypted, peer identity = static key. This is what libp2p uses underneath. |
| RPC | `axum` + JSON-RPC 2.0 | Ethereum-compatible shape; tooling already knows it. |
| Metrics | `prometheus` + `tracing` | You cannot run a network you cannot observe. |
| CLI | `clap` (no colour) | Colour pulls in 8 transitive crates for zero value in a piped tool. |

**Dependency policy.** Every crate in a consensus path is supply-chain surface
*and* a potential source of "we upgraded and the chain forked." Consensus code
takes dependencies only for audited cryptography. Everything else — encoding,
merkle trees, P2P framing, difficulty maths — we write.

---

## Part 2 — Target folder structure

```
zavion/
├── Cargo.toml                      workspace root, shared deps, release profile
├── rust-toolchain.toml             pinned compiler — reproducible consensus builds
├── README.md
├── docs/
│   ├── 00-MASTER-ROADMAP.md        this file
│   ├── 01-ARCHITECTURE.md
│   ├── LEARNING-LOG.md             what is built, and what it taught
│   └── NN-<milestone>.md           expanded spec, written when we reach it
├── crates/
│   ├── zavion-primitives/   ✅ M0  Hash256, U256, Amount, Address, bech32m, targets
│   ├── zavion-codec/        ✅ M0  canonical consensus serialization
│   ├── zavion-crypto/       ✅ M1  SHA-256, merkle, Ed25519, keystore
│   ├── zavion-cli/          ✅ M1  the `zavion` binary
│   ├── zavion-utxo-lab/        M3  UTXO ledger — the comparison, built not read
│   ├── zavion-types/           M4  Transaction, Block, Header, Receipt
│   ├── zavion-state/           M5  account state, state trie
│   ├── zavion-consensus/       M6  validation rules, PoW, difficulty, fork choice
│   ├── zavion-storage/         M7  redb schemas, atomic block application
│   ├── zavion-mempool/         M8  admission, eviction, fee market
│   ├── zavion-p2p/             M9  Noise transport, peers, gossip
│   ├── zavion-sync/           M10  headers-first sync, reorg handling
│   ├── zavion-rpc/            M11  JSON-RPC + REST
│   ├── zavion-node/           M12  the daemon that wires it all together
│   ├── zavion-vm/             M13  the ZVM
│   ├── zavion-lang/           M14  compiler front end -> ZVM bytecode
│   ├── zavion-sdk/            M15  client library
│   └── zavion-staking/        M16  PoS, validators, slashing, governance
├── explorer/                  M11  web front end
├── deploy/                    M12  Dockerfiles, compose, devnet topology
└── testing/
    ├── fuzz/                        cargo-fuzz targets
    ├── integration/                 multi-node scenarios
    └── vectors/                     cross-implementation test vectors
```

## Part 3 — Dependency graph

Arrows point from dependent to dependency. **A crate may never depend on
anything to its right.** This is enforced by the compiler, not by discipline.

```
                        ┌──────────────────┐
                        │ zavion-primitives│   no I/O, no crypto, no async
                        └────────▲─────────┘
                                 │
         ┌───────────────┬───────┴────────┬──────────────────┐
         │               │                │                  │
   ┌─────┴─────┐   ┌─────┴──────┐   ┌─────┴──────┐    ┌──────┴──────┐
   │zavion-    │   │zavion-     │   │zavion-     │    │zavion-      │
   │codec      │   │crypto      │   │utxo-lab    │    │sdk          │
   └─────▲─────┘   └─────▲──────┘   └────────────┘    └─────────────┘
         │               │
         └───────┬───────┘
                 │
          ┌──────┴───────┐
          │ zavion-types │           Transaction, Block, Header
          └──────▲───────┘
                 │
      ┌──────────┼─────────────┬───────────────┐
      │          │             │               │
┌─────┴────┐ ┌───┴─────┐  ┌────┴─────┐   ┌─────┴────┐
│zavion-   │ │zavion-  │  │zavion-   │   │zavion-vm │
│state     │ │storage  │  │mempool   │   └─────┬────┘
└─────▲────┘ └───▲─────┘  └────▲─────┘         │
      │          │             │          ┌────┴──────┐
      └────┬─────┴─────────────┘          │zavion-lang│
           │                              └───────────┘
   ┌───────┴────────┐
   │zavion-consensus│                 validation rules + fork choice
   └───────▲────────┘
           │
    ┌──────┴──────┬──────────────┐
    │             │              │
┌───┴─────┐ ┌─────┴────┐  ┌──────┴──────┐
│zavion-  │ │zavion-   │  │zavion-      │
│p2p      │ │sync      │  │staking      │
└───▲─────┘ └─────▲────┘  └──────▲──────┘
    │             │              │
    └──────┬──────┴──────────────┘
           │
     ┌─────┴──────┐        ┌────────────┐
     │zavion-rpc  │◄───────┤zavion-node │  the only crate that knows about
     └────────────┘        └────────────┘  config files, ports and signals
```

**Why this shape matters.** `zavion-consensus` cannot see `zavion-rpc`. That
makes "the RPC layer accidentally influenced block validation" a compile error
rather than a subtle consensus bug. Bitcoin Core spent years extracting
`libbitcoinkernel` to get this property retroactively; we get it for free by
starting with it.

---

# Part 4 — The milestones

---

## ✅ M0 — Foundations: types, encoding, environment

**Difficulty:** 🔥🔥 · **Status:** COMPLETE · **Time:** ~1 week

### Goal
A workspace, a pinned toolchain, and the vocabulary types every later crate
speaks — with a canonical binary encoding that makes hashing meaningful.

### Concepts
Cargo workspaces · newtype pattern · checked arithmetic · endianness ·
canonical encoding · BCH error-correcting codes · finite fields ·
allocation-bomb DoS · reproducible builds.

### Theory

**Why canonical encoding is the foundation of everything.** In a blockchain,
identity is defined by hashing:

```
txid       = H(serialize(tx))
block hash = H(serialize(header))
```

If a value has two valid encodings it has two identities. An attacker takes your
broadcast transaction, re-encodes one integer non-minimally, and rebroadcasts.
Both are valid. Theirs confirms under an id you have never seen. Your wallet,
watching for the original txid, concludes the payment failed and retries — and
you pay twice. **This is transaction malleability**, and it is the technical core
of the Mt. Gox story and the reason Bitcoin needed segwit.

The rule, enforced on decode: *exactly one byte string per value.*

**Why a 256-bit integer type.** Proof-of-work asks one question:
`U256(block_hash) <= target`. You cannot answer that with `u64`.

```
P(one hash succeeds) = (target + 1) / 2^256
expected attempts    = 2^256 / (target + 1)      <- "work"
```

`2^256` does not fit in a `U256`, so work is computed with an identity:

```
2^256 / (t+1) = (2^256 - t - 1)/(t+1) + 1 = (~t)/(t+1) + 1
```

When a quantity overflows your word size, look for an algebraic identity before
reaching for a bigger integer.

**Why bech32m.** Treat the address body as a polynomial over GF(32) and append 6
symbols making it divisible by a fixed degree-6 generator. Minimum Hamming
distance 6 gives, for strings ≤ 90 characters:

- any 1–4 character substitutions → **always** detected
- ≥5 substitutions → missed with probability < 2⁻³⁰
- any single transposition/insertion/deletion → **always** detected

Base58Check's truncated-hash checksum offers no such guarantee for the errors
humans actually make.

### Built

```
crates/zavion-primitives/src/
  hash.rs        Hash256 — 32-byte digest, natural byte order (NOT Bitcoin's reversed display)
  uint.rs        U256 — 4×u64 limbs, checked add/sub/mul, shift-subtract division
  target.rs      CompactTarget — Bitcoin nBits format, work computation
  amount.rs      Amount — u64 zeps, checked-only arithmetic, strict decimal parser
  address.rs     Address — versioned 32-byte payload
  bech32m.rs     BIP-350 from scratch: polymod, hrp_expand, convert_bits
  error.rs       one flat enum per crate
  lib.rs         Network enum: chain ids, ports, HRPs, difficulty floors

crates/zavion-codec/src/
  varint.rs      canonical LEB128 — rejects every non-minimal spelling
  reader.rs      bounds-checked cursor; checked_len() is the allocation-bomb defence
  traits.rs      Encode/Decode; from_bytes() rejects trailing bytes
  impls.rs       field-by-field encodings for every primitive
  lib.rs         protocol limits, all in one auditable place
```

### Key APIs

```rust
// primitives
Hash256::{new, from_hex, to_hex, from_slice, short, leading_zero_bits}
U256::{from_be_bytes, to_be_bytes, bits, checked_add, checked_mul, div_mod, shl, shr, not}
CompactTarget::{to_target, from_target, work, difficulty, is_met_by}
Amount::{from_zeps, from_zon_str, to_zon_string, checked_add, checked_sum, is_within_cap}
Address::{from_pubkey_hash, contract, to_bech32, from_bech32, to_raw, from_raw}
bech32m::{encode, decode, encode_5bit, decode_5bit}
Network::{chain_id, hrp, max_target, default_p2p_port, default_rpc_port}

// codec
trait Encode  { fn encode<W: Write>(&self, w: &mut W) -> Result<()>; fn encoded_len(&self) -> usize; fn to_vec(&self) -> Vec<u8>; }
trait Decode  { fn decode(r: &mut Reader) -> Result<Self>; fn from_bytes(b: &[u8]) -> Result<Self>; }
Reader::{read_u8, read_u16, read_u32, read_u64, read_bool, read_array, read_bytes, checked_len}
```

### Common mistakes
1. **Deriving `Ord` on limb arrays.** `[u64;4]` compares `limbs[0]` first — the
   *least* significant. Silently wrong ordering breaks `hash <= target`.
2. **`Vec::with_capacity(n)` where `n` came off the wire.** Ten bytes of varint,
   18 exabytes requested, node dead.
3. **Forgetting the compact-target sign bit.** `0x00800000` in the mantissa is a
   sign bit inherited from OpenSSL. Encode without normalising and you emit a
   "negative" target.
4. **Floats for money.** `0.1 + 0.2 != 0.3`. Different rounding on different
   nodes = disagreement about who owns what = chain split.
5. **Accepting trailing bytes after a decoded value.** Malleability by a
   different door.
6. **Non-minimal varints.** Same.

### Security considerations
- No `unsafe` anywhere in primitives (`#![forbid(unsafe_code)]`).
- No panics reachable from untrusted input — a panic in a decoder is a remote DoS.
- Every collection decode takes an explicit limit; there is deliberately **no**
  blanket `impl Decode for Vec<T>`.
- `overflow-checks = true` even in release: halting beats inflating the supply.

### Tests (106 passing)
Exhaustive single-character substitution and adjacent-transposition sweeps over a
real address (>1000 mutations, all must be rejected) · both BIP-173 and BIP-350
official vector sets · reconstructing the BIP-350 `abcdef` vector from first
principles · exhaustive 2-byte varint space (every string either decodes
canonically or is rejected) · `a == q*b + r` property for U256 division ·
allocation-bomb refusal · cap-violation detection in `Amount::checked_sum`.

### How real chains do this
- **Bitcoin:** `CompactSize` varints with a minimal-encoding rule; `arith_uint256`
  hand-rolled for exactly our reasons; Base58Check then bech32/bech32m.
- **Ethereum:** RLP — canonical by construction, but its "everything is a byte
  string or a list" model pushes type information into application code. 20-byte
  addresses with an EIP-55 *case-based* checksum, which is weaker and confuses
  every new user.
- **Solana:** Borsh (Binary Object Representation Serializer for Hashing) —
  designed for canonicity, same motivation as ours. Addresses are raw 32-byte
  public keys, base58-encoded, no checksum beyond the key itself.

### Deliverable ✅
`cargo test -p zavion-primitives -p zavion-codec` — 106 green.

### Challenge — **done as part of the build**
Implement bech32m from scratch and prove, by exhaustive test, that no
single-character substitution in a 63-character address is ever accepted.

---

## ✅ M1 — The cryptographic core

**Difficulty:** 🔥🔥🔥 · **Status:** COMPLETE · **Time:** ~2 weeks

### Goal
Hash, sign, verify, commit and store keys — with every choice justified and every
sharp edge documented.

### Concepts
Merkle–Damgård · length extension · domain separation · birthday bound ·
Edwards curves · deterministic nonces · signature malleability · cofactor
subtleties · merkle proofs · second-preimage attacks · memory-hard KDFs · AEAD ·
associated data.

### Theory

**SHA-256 as a construction.** Pad to a multiple of 512 bits (append `0x80`,
zeros, then the bit length as big-endian u64), then fold each block into a
256-bit state:

```
 IV ──►┌───┐   ┌───┐   ┌───┐
       │ f │──►│ f │──►│ f │──► digest
       └───┘   └───┘   └───┘
         ▲       ▲       ▲
         B0      B1      B2
```

Each round mixes eight registers using `Σ0, Σ1, ch, maj` and a round constant
`K[i]` = the fractional part of the cube root of the i-th prime — a
"nothing-up-my-sleeve" number, so nobody can claim the constants hide a backdoor.
The final feed-forward addition is what makes `f` one-way; without it the rounds
would be an invertible permutation.

**Length extension.** The digest *is* the state after the last block, so anyone
knowing `H(m)` and `len(m)` can compute `H(m ‖ pad ‖ x)` without knowing `m`.
This is why `sha256(secret ‖ message)` is never a MAC, and why we use tagged
hashing everywhere.

**Domain separation.**

```
tagged(tag, m) = SHA256( SHA256(tag) ‖ SHA256(tag) ‖ m )
```

`SHA256(tag)` is 32 bytes, so the prefix is exactly 64 bytes = one full
compression block. Three properties: different tags are unrelated hash functions;
length extension becomes impossible for free; the prefix is precomputed once.

**Why the merkle tree is shaped the way it is.** Bitcoin hashes leaves and
internal nodes identically, so a 64-byte *transaction* can also be a valid
internal node — letting an attacker hand a light client a proof for a transaction
that was never in the block. Bitcoin also duplicates the last hash on odd levels,
so `[a,b,c]` and `[a,b,c,c]` share a root (CVE-2012-2459 — a network-wide DoS that
sat undiscovered for three years). We use RFC 6962: split at the largest power of
two strictly below `n`, and tag leaves and branches differently.

```
 n = 5 ->  split at 4              proof for leaf 2 = [ L3, n01, (right subtree root) ]
                root
              ╱      ╲                   verify: h = leaf(x)
         (0..4)      (4..5)                      h = branch(h, sib) or branch(sib, h)
         ╱    ╲          │                       ... directions DERIVED from index+total
    (0..2)   (2..4)     L4                       h == root ?
     ╱  ╲     ╱  ╲
    L0  L1   L2  L3
```

**Why Ed25519.**

| | Ed25519 | secp256k1 ECDSA | BLS12-381 |
|---|---|---|---|
| Nonce | **deterministic** | random — reuse leaks the key | n/a |
| Malleability | none | `(r,s)` and `(r,−s)` both valid | none |
| Aggregation | no | no | **yes** |
| Verify | fast | fast | slow (pairings) |

Reused ECDSA nonces broke the PlayStation 3 signing key and have drained wallets
on weak Android RNGs. Ed25519 derives its nonce as `H(secret_half ‖ message)` —
no RNG at signing time, so no RNG to get wrong.

**The most dangerous thing in the whole milestone: "Ed25519" is not one
algorithm.** Implementations disagree about small-order public keys,
non-canonical `S` values, and cofactored vs cofactorless verification. In an app
that is a curiosity; **in consensus it is a chain split** — node A accepts what
node B rejects and the network partitions permanently. Zcash wrote ZIP-215 purely
to nail one answer down. **Zavion's rule: `verify_strict`, always.**

**Why Argon2id, not PBKDF2.** PBKDF2 is iterated HMAC-SHA-256 — precisely what a
mining ASIC computes billions of times per second. Argon2id forces each guess to
touch a large memory block, collapsing the GPU parallelism advantage.

```
$10k attacker, 50-bit password:
  PBKDF2-SHA256 (100k iters)  ~10^8 guesses/s  ->  broken in ~4 months
  Argon2id (64 MiB, t=3)      ~10^3 guesses/s  ->  ~36 million years
```

**Why the keystore metadata is authenticated.** KDF parameters must sit in the
file in plaintext or you could not derive the key. So an attacker can edit them.
Rewrite `m_cost` from 64 MiB to 8 KiB, wait for you to unlock, and they now have a
feasible offline attack. Binding all metadata into the AEAD's associated data
makes that fail closed. Real keystore formats have shipped without this.

### Built

```
crates/zavion-crypto/src/
  sha256_ref.rs  SHA-256 from scratch — learning + differential testing ONLY
  hash.rs        sha256, sha256d, Tag, and the domain-tag registry
  merkle.rs      RFC 6962 tree, proofs, verification
  keys.rs        SecretKey (zeroizing, redacted Debug), PublicKey, address derivation
  signature.rs   Signature, sign, verify_strict
  keystore.rs    Argon2id + ChaCha20-Poly1305 with authenticated metadata
crates/zavion-cli/src/
  main.rs        the `zavion` binary
  password.rs    password sourcing, ranked by safety
```

### Domain tags (the complete registry)

```
Zavion/TxId/v1         Zavion/SigHash/v1      Zavion/BlockHeader/v1
Zavion/MerkleLeaf/v1   Zavion/MerkleBranch/v1 Zavion/MerkleEmpty/v1
Zavion/Address/v1      Zavion/KeystoreAAD/v1
```
Every tag ends `/v1`: changing what a hash covers is a consensus change, and
bumping the tag makes old and new provably distinct instead of silently
incompatible.

### Common mistakes
1. **Using `verify` instead of `verify_strict`.** The single highest-severity
   mistake available in this milestone.
2. **Signing raw user bytes.** Always sign a domain-separated hash. The "malicious
   dApp got me to sign a message that was actually a transaction" attack lives here.
3. **Deriving `Debug` on key material.** Private keys end up in log aggregators.
4. **Bitcoin-style odd-node duplication** in the merkle tree.
5. **Same hash function for leaves and branches.**
6. **Nonce reuse in the AEAD.** Catastrophic for any stream cipher.
7. **Distinguishable keystore errors.** "Wrong password" vs "bad MAC" is an oracle.
8. **Trusting `proof.total`.** See the test
   `total_is_only_checked_through_the_path_shape_it_implies` — a valid proof does
   *not* uniquely determine the leaf count. Read the count from the header.

### Tests (71 passing)
FIPS 180-4 vectors including the million-`a` case · reference SHA-256 vs `sha2`
across every padding boundary and 2000 pseudorandom inputs · sha256d anchored
against the **real Bitcoin genesis merkle root** · RFC 8032 Ed25519 vectors ·
**every single bit flip** in a signature (512) and in a message rejected ·
strict-vs-lax containment · every merkle proof for every tree size 1..64 ·
tampered-proof matrix · CVE-2012-2459 regression · every ciphertext bit flip
detected · every KDF parameter authenticated · salt/nonce freshness.

### How real chains do this
- **Bitcoin:** double SHA-256 everywhere, no domain separation (hence the merkle
  attack), secp256k1 ECDSA then Schnorr (BIP-340) in Taproot — which *did* adopt
  tagged hashing, vindicating the design.
- **Ethereum:** Keccak-256 (not SHA-3 standard — it froze pre-standardisation),
  secp256k1 ECDSA with `v` recovery so addresses can be recovered from signatures
  (clever, saves 32 bytes/tx), BLS12-381 for consensus-layer aggregation.
- **Solana:** Ed25519 like us, addresses are the raw public key (no hash — faster,
  but no post-quantum hedge and no clean contract-address space). Batch
  verification via a dedicated syscall.

### Deliverable ✅
```
zavion demo                       # guided tour, all invariants checked live
zavion key new --out w.json --password-file pw.txt
zavion key sign --file w.json --text "send 10.5 ZON" --password-file pw.txt
zavion key verify --pubkey <PK> --signature <SIG> --text "send 10.5 ZON"
zavion merkle proof --index 1 <hash> <hash> <hash>
zavion target 0x1d00ffff
```

### Challenge — **done as part of the build**
Implement SHA-256 from scratch and differentially test it against `sha2` on
thousands of inputs; then anchor `sha256d` against Bitcoin's genesis merkle root
so your hashing is tied to 17 years of public record, not to your own opinion.

---

## M2 — Wallets: mnemonics, HD derivation, key management

**Difficulty:** 🔥🔥🔥 · **Time:** ~1 week

### Goal
A wallet a human can actually back up: 24 words on paper, restoring an unlimited
tree of addresses.

### Concepts
BIP-39 (entropy → mnemonic) · PBKDF2 seed stretching · BIP-32 hierarchical
deterministic derivation · **SLIP-0010** · BIP-44 derivation paths · passphrase
("25th word") · hardened vs non-hardened derivation · watch-only wallets.

### Theory

**BIP-39.** 256 bits of entropy + an 8-bit checksum = 264 bits = 24 words of 11
bits each from a 2048-word list. The wordlist is chosen so the first 4 letters are
unique (typing shortcuts) and no two words are confusable.

```
entropy(256b) ‖ checksum(8b = first 8 bits of SHA256(entropy))
  -> 24 groups of 11 bits -> 24 words
  -> seed = PBKDF2-HMAC-SHA512(mnemonic, "mnemonic"+passphrase, 2048 iters, 64 bytes)
```

**The critical gotcha: BIP-32 does not work with Ed25519.** BIP-32's
non-hardened derivation relies on the linearity `pubkey(a+b) = pubkey(a) +
pubkey(b)`, which holds for secp256k1 scalars. Ed25519 *clamps* its scalars
(clears low bits, sets a high bit), destroying that linearity. **SLIP-0010** is
the answer: for Ed25519, only hardened derivation is defined. This means Zavion
cannot have non-hardened xpub-style watch-only address generation — a real
trade-off you must be able to explain.

**Why hardened derivation exists at all.** With non-hardened derivation, an
extended *public* key plus any one child *private* key lets an attacker recover
the *parent* private key — and hence every sibling. Hardened derivation feeds the
private key into the HMAC, breaking that chain.

### Files
```
crates/zavion-crypto/src/
  bip39.rs        wordlist (embedded, checksum-verified), entropy<->mnemonic, seed
  slip10.rs       Ed25519 HD derivation, hardened only
  derivation.rs   BIP-44-style path parsing: m/44'/7717'/0'/0'/i'
  wordlists/english.txt
crates/zavion-cli/src/cmd_wallet.rs
```

### APIs
```rust
Mnemonic::{generate(WordCount), from_phrase, to_phrase, to_seed(&passphrase), entropy}
DerivationPath::{from_str, to_string, child, is_hardened}   // "m/44'/7717'/0'/0'/0'"
ExtendedKey::{from_seed, derive_child(index), secret_key, chain_code}
Wallet::{from_mnemonic, account(n), address_at(index), addresses(range)}
```

### Common mistakes
- Using BIP-32 unmodified with Ed25519 — produces keys, produces wrong keys.
- Forgetting the mnemonic checksum, so typos silently create a *valid empty wallet*.
- Not normalising the mnemonic to NFKD before PBKDF2 (breaks non-ASCII wordlists).
- Storing the seed instead of the entropy (you can derive one way only).
- Off-by-one in the 11-bit packing.

### Security
- Wordlist must be embedded and checksummed at build time, never downloaded.
- Mnemonic must live in `Zeroizing` and never touch a log or an error message.
- The passphrase creates a *different wallet*, not a locked one — an empty
  passphrase and a wrong passphrase both produce valid, different, empty wallets.
  Your UI must make this impossible to stumble into.

### Tests
All 24 official BIP-39 English vectors · SLIP-0010 Ed25519 test vectors ·
round-trip entropy→mnemonic→entropy for 10,000 random inputs · checksum rejects
every single-word substitution · derivation path parser rejects malformed input.

### How real chains do this
Bitcoin: BIP-32/39/44, non-hardened xpubs enable watch-only wallets and are
heavily used by exchanges. Ethereum: same, path `m/44'/60'/0'/0/i`. Solana: BIP-44
with SLIP-0010, path `m/44'/501'/i'/0'` — hardened throughout, same constraint we
have.

### Deliverable
`zavion wallet new --words 24`, `zavion wallet restore`, `zavion wallet addresses --count 20`

### 🏆 Challenge
Build `zavion wallet audit`: given a mnemonic, derive the first 100 addresses,
then **prove** determinism by restoring from the phrase in a fresh process and
diffing. Then deliberately corrupt one word and show the checksum catches it.

---

## M3 — Ledger models: UTXO vs Accounts (build both, then choose)

**Difficulty:** 🔥🔥🔥🔥 · **Time:** ~2 weeks

### Goal
Understand both models well enough to defend the choice — by implementing the one
we are *not* going to use.

### Theory

```
UTXO                                    ACCOUNT
────                                    ───────
State = set of unspent outputs          State = map address -> {balance, nonce, code, storage}

  tx: [in: out#3, out#7] -> [out: A, B]   tx: from A, to B, value V, nonce N

+ Trivially parallel validation         + Tiny state per user
+ Perfect privacy hygiene (new addr)    + Natural fit for stateful contracts
+ No replay problem (outputs unique)    + Simple mental model
+ Stateless-ish clients                 + Cheap balance queries

− "Balance" is a wallet-side sum        − Nonce ordering forces sequential per-account
− Change outputs everywhere             − Replay protection must be designed in
− Contracts need heroics (eUTXO)        − Parallelism needs access lists (Solana)
− State grows with output count         − State bloat is permanent
```

**The decisive argument for Zavion:** we are building a virtual machine with
persistent contract storage. In UTXO, "contract state" must be threaded through
outputs explicitly, and two users cannot touch the same contract in one block
without contention. Cardano's eUTXO makes this work, and the resulting developer
experience is a genuine barrier. We choose **accounts**.

**But you will build UTXO first**, because: (a) you cannot claim to understand the
trade-off you did not implement, (b) UTXO teaches coin selection, dust, and
transaction graphs, and (c) our L2 milestone will use UTXO-style commitments.

### Files
```
crates/zavion-utxo-lab/src/
  outpoint.rs     OutPoint { txid, index }
  txout.rs        TxOut { value, script_pubkey }
  utxo_set.rs     the set, with add/spend/rollback
  coin_select.rs  branch-and-bound + knapsack fallback
  lib.rs
```

### Algorithms
**Coin selection** is a genuine optimisation problem. Implement:
1. **Branch and bound** (Bitcoin Core's default) — searches for an exact match
   that avoids creating change entirely. Changeless transactions are smaller,
   cheaper and leak less.
2. **Knapsack** fallback with randomised rounds.
3. Score by: fee cost, change-output creation, UTXO-set impact, privacy leakage.

### Common mistakes
- Forgetting that spending must be **atomic** with adding the new outputs.
- No rollback path — you need it for reorgs (M10).
- Coin selection that always picks largest-first: destroys privacy and bloats the set.
- Ignoring dust: outputs costing more to spend than they are worth.

### Tests
Double-spend rejected · rollback restores the exact prior set · coin selection
never overspends · property test: sum(inputs) − sum(outputs) == fee, always.

### How real chains do this
Bitcoin/Litecoin/Monero: UTXO. Ethereum/BSC/Avalanche C-chain: accounts. Cardano:
eUTXO (UTXO + datums, contracts as validators). Solana: accounts, but with
mandatory **access lists** so the runtime knows which accounts a tx touches and can
execute non-overlapping transactions in parallel — the key insight behind Sealevel.

### Deliverable
`zavion-utxo-lab` with a working UTXO ledger + coin selector, and a written
comparison in `docs/03-ledger-models.md` in your own words.

### 🏆 Challenge
Implement branch-and-bound coin selection and demonstrate, on a realistic wallet
of 200 UTXOs, that it produces changeless transactions more often than knapsack —
with measurements, not assertions.

---

## M4 — Transactions

**Difficulty:** 🔥🔥🔥🔥 · **Time:** ~1 week

### Goal
A signed, fee-paying, replay-proof transaction type.

### Theory

**The sighash is not the txid.** The signature covers a *different* hash from the
transaction id, because the signature cannot cover itself. Getting this wrong is
how you build a chain where signatures are replayable.

```
sighash = tagged(SIGHASH, encode(chain_id, nonce, to, value, fee_cap, data, valid_until))
txid    = tagged(TXID,    encode(everything including the signature))
```

**Replay protection, three layers:**
1. **chain_id** in the sighash — a testnet transaction is not valid on mainnet.
   Ethereum learned this the hard way: post-DAO-fork, transactions replayed across
   both chains and drained accounts until EIP-155 added a chain id.
2. **nonce** per account — each transaction from an account has a strictly
   increasing number, so it can be included exactly once.
3. **valid_until** height — bounds how long a signed transaction can linger.

**Fee model (EIP-1559 shaped).** A first-price auction makes users guess and
overpay. Instead:

```
base_fee    burned, adjusts algorithmically toward 50% block fullness
tip         paid to the block producer
max_fee     user's ceiling
effective   = min(max_fee, base_fee + tip)
```

Burning the base fee removes the miner's incentive to fake congestion, and makes
fee estimation nearly trivial for wallets.

### Files
```
crates/zavion-types/src/
  transaction.rs  Transaction, TxKind, SignedTransaction
  sighash.rs      the signing payload — its own file because it is that important
  receipt.rs      execution outcome
  fee.rs          base fee maths
```

### Data structures
```rust
pub struct Transaction {
    pub chain_id:    u64,
    pub nonce:       u64,
    pub max_fee:     Amount,       // per gas unit
    pub tip:         Amount,
    pub gas_limit:   u64,
    pub to:          Option<Address>,   // None = contract creation
    pub value:       Amount,
    pub data:        Vec<u8>,
    pub valid_until: u64,
}
pub struct SignedTransaction { tx: Transaction, pubkey: PublicKey, signature: Signature }
```

### Common mistakes
- Signature covering the txid (circular) or the txid not covering the signature
  (malleable).
- No chain id → cross-network replay.
- Nonce gaps handled wrongly in the mempool (M8).
- Fee computed on a *decoded* size rather than the canonical encoded size.
- Not rejecting `value + fee > balance` before execution.

### Tests
Signature verifies for the exact payload and nothing else · chain id change
invalidates · every field change changes the sighash · txid stable across
re-encode · fee arithmetic never overflows.

### 🏆 Challenge
Write a fuzz target that mutates encoded transactions and asserts that **no**
mutation ever produces a transaction that both decodes successfully *and* keeps
the original txid.

---

## M5 — Blocks, headers, and the chain

**Difficulty:** 🔥🔥🔥 · **Time:** ~1 week

### Goal
A block type, a genesis block, and a chain that can be extended and validated.

### Theory

**Header/body split is the reason light clients exist.** The header is fixed-size
and commits to everything:

```
┌─ BlockHeader (fixed size, this is what gets hashed) ──────┐
│ version        u32                                        │
│ prev_hash      Hash256   ─────► the "chain" in blockchain │
│ merkle_root    Hash256   ─────► commits to all txs        │
│ state_root     Hash256   ─────► commits to all balances   │
│ receipts_root  Hash256   ─────► commits to all outcomes   │
│ timestamp      u64                                        │
│ height         u64                                        │
│ bits           CompactTarget                              │
│ nonce          u64                                        │
└───────────────────────────────────────────────────────────┘
```

A phone syncs 100 bytes per block instead of 4 MB, and can still verify any
payment with a merkle proof. **Zavion includes `state_root` in the header** —
Bitcoin does not, which is why Bitcoin light clients cannot verify balances,
only inclusion.

**Genesis is special and must be hardcoded.** It has no parent, its state root
commits to the initial allocation, and its hash is the network's identity. Nodes
with different genesis hashes must refuse to peer — this is the cheapest possible
network partition check.

### Files
```
crates/zavion-types/src/{header.rs, block.rs, genesis.rs}
crates/zavion-consensus/src/chain.rs
```

### Common mistakes
- Variable-size header (breaks mining and light clients).
- Timestamp not validated → difficulty manipulation.
- Genesis produced by code that could change → different nodes, different genesis.
- Merkle root computed over a different tx order than the block stores.

### 🏆 Challenge
Build `zavion chain simulate --blocks 1000` producing a valid in-memory chain, and
`zavion chain verify` that re-validates every rule from genesis.

---

## M6 — Proof of Work and difficulty adjustment

**Difficulty:** 🔥🔥🔥🔥 · **Time:** ~2 weeks

### Goal
Mine real blocks; keep block time stable as hash power changes.

### Theory

**Mining is a Poisson process.** Each hash is an independent Bernoulli trial, so
inter-block times are exponentially distributed. This has consequences people
consistently get wrong: with a 15-second target, ~37% of blocks arrive more than
15 seconds apart, and blocks *do* sometimes arrive 2 minutes apart with no
difficulty change needed. Do not "fix" variance you should expect.

**Retargeting.**
```
new_target = old_target * actual_timespan / expected_timespan
```
Clamped to a 4× change per period (Bitcoin's rule) so a hash-rate spike cannot
whipsaw the chain. Bitcoin retargets every 2016 blocks; Ethereum PoW adjusted
every block with a damped formula. Zavion: every 120 blocks (~30 min), clamped 4×.

**The timestamp attack.** Timestamps are miner-supplied, and difficulty depends
on them, so a miner can lie to lower difficulty. Defences:
- must exceed the **median of the last 11 blocks** (so a single liar cannot move it)
- must not exceed network-adjusted time + 2 hours

**Why "most work" and not "longest chain".** Chain length is trivially gamed by
mining many low-difficulty blocks. Fork choice compares **cumulative work** =
Σ 2²⁵⁶/(target+1). "Longest chain" is a persistent misnomer.

### Files
```
crates/zavion-consensus/src/{pow.rs, difficulty.rs, timestamp.rs, work.rs}
crates/zavion-node/src/miner.rs
```

### Common mistakes
- Summing *difficulty* or block *counts* instead of work.
- Off-by-one in the retarget window (Bitcoin's famous off-by-one is consensus now
  and can never be fixed).
- Not clamping the adjustment factor.
- Mining loop that re-serialises the whole header per attempt instead of patching
  the nonce bytes in place.

### Security
Time-warp attacks · selfish mining (profitable above ~25-33% hash power) · 51%
attacks and why 6 confirmations ≈ safe · difficulty-bomb style griefing.

### How real chains do this
Bitcoin: 2016 blocks, 4× clamp, 10-min target. Ethereum (pre-Merge): per-block
adjustment plus a "difficulty bomb" deliberately designed to force the PoS
migration. Solana: no PoW; uses Proof of History, a verifiable delay function
providing a cryptographic clock so validators agree on ordering without
communicating.

### 🏆 Challenge
Mine 1000 devnet blocks, plot the inter-block time histogram, and show it matches
an exponential distribution. Then simulate a 10× hash-rate spike and show
difficulty converging back to target — with a graph.

---

## M7 — Persistent storage

**Difficulty:** 🔥🔥🔥🔥 · **Time:** ~1.5 weeks

### Goal
A crash-safe, reorg-safe database. A node killed mid-block must restart consistent.

### Theory

**Why redb.**

| | redb | RocksDB | LMDB | sled |
|---|---|---|---|---|
| Language | pure Rust | C++ | C | pure Rust |
| Structure | B-tree, MVCC | LSM | B+tree, MVCC | LSM-ish |
| Best at | mixed read/write, snapshot reads | write-heavy | read-heavy | — |
| Toolchain | none | C++ compiler | C compiler | none |
| Status | active | Meta | stable | stagnant |

A blockchain's access pattern is **batched atomic writes** (one block at a time)
with **heavy concurrent reads** (RPC, sync serving). MVCC snapshot reads let RPC
serve a consistent view while a block is being applied. LSM's advantage —
absorbing random-key write storms — is not our workload.

**The atomicity requirement.** Applying a block touches the block store, the state
map, the tx index and the chain tip. If the process dies between two of those, the
node is corrupt. Everything goes in **one transaction**, and the chain tip is
written **last** — so the tip is the commit point, and a crash before it means the
block simply never happened.

**Reorg safety.** Store undo/reverse-diff data per block so you can walk backwards
without recomputing from genesis.

### Schemas
```
blocks:        Hash256           -> Block bytes
headers:       Hash256           -> Header bytes
height_index:  u64               -> Hash256           (canonical chain only)
accounts:      Address           -> Account
tx_index:      Hash256           -> (block hash, index)
undo:          Hash256           -> UndoLog
meta:          &str              -> tip, genesis, schema version
```

### Common mistakes
- Writing the tip before the data.
- No schema version → a format change silently corrupts old databases.
- Iterating the whole state to compute a root (use an incremental trie).
- Unbounded undo history (prune below finality).

### 🏆 Challenge
Write a crash-consistency test: apply blocks in a subprocess, `SIGKILL` it at
randomised points, restart, and assert the database is always at a valid tip with
no partial state. Run 500 iterations.

---

## M8 — Mempool and the fee market

**Difficulty:** 🔥🔥🔥🔥 · **Time:** ~1 week

**Goal.** Hold pending transactions, order them by value, and survive being spammed.

**Concepts.** Admission policy · nonce gaps and queued vs pending · replace-by-fee
· eviction under memory pressure · fee estimation · MEV.

**Theory.** The mempool is the most adversarial data structure in the node: it
accepts unauthenticated data from strangers and must stay bounded. Structure it as
per-account nonce-ordered queues plus a global priority index by effective fee.
Only transactions with *contiguous* nonces from the account's current nonce are
"pending"; the rest are "queued" and must be capped hard.

**Replace-by-fee** needs a minimum bump (e.g. 12.5%) or an attacker cycles
transactions to spam the network for free.

**Common mistakes.** Unbounded queued-transaction maps (the classic node-killer) ·
evicting by arrival time instead of fee rate · re-validating everything on every
new block instead of incrementally · ignoring the base-fee change when re-checking.

**How real chains do this.** Bitcoin: ancestor/descendant package limits, BIP-125
RBF. Ethereum: pending/queued split, 1.1× replacement bump, and an entire MEV
supply chain (Flashbots) built on mempool ordering. Solana: no mempool at all —
transactions are forwarded straight to the leader, trading fairness for latency.

**🏆 Challenge.** Spam your mempool with 100,000 transactions from 1000 accounts
including nonce gaps and replacements. Prove memory stays bounded and that the
top-of-block selection is genuinely fee-optimal.

---

## M9 — Peer-to-peer networking

**Difficulty:** 🔥🔥🔥🔥🔥 · **Time:** ~3 weeks

**Goal.** Nodes find each other, authenticate, and gossip blocks and transactions.

**Concepts.** TCP framing · Noise protocol (XX handshake) · handshake versioning ·
peer scoring and banning · gossip vs flooding · eclipse attacks · Sybil resistance
· NAT traversal · `tokio` and the readiness (epoll) vs completion (IOCP) I/O models.

**Theory.** Every message is `magic ‖ length ‖ checksum ‖ payload`, with the length
checked against a hard cap *before* allocating. The Noise **XX** handshake gives
mutual authentication with identity hiding; the peer's static public key *is* its
node id. Building this by hand — rather than importing libp2p — is the point: you
will understand exactly what a handshake proves.

**Eclipse attacks** are the subtle threat: fill a victim's peer table with your own
nodes and you control its entire view of the chain. Defences: bucket peers by IP
subnet, reserve outbound slots, prefer long-lived peers, and require a diversity of
`/16`s.

**Common mistakes.** Trusting the length prefix · no read/write timeouts (slowloris)
· unbounded per-peer queues · flooding instead of gossiping (O(n²) traffic) · no
peer scoring, so one bad peer can waste unlimited bandwidth.

**🏆 Challenge.** Build a 20-node local network in Docker where nodes discover each
other from a single seed. Then partition it with `iptables`, heal it, and show the
network reconverges.

---

## M10 — Synchronisation and fork resolution

**Difficulty:** 🔥🔥🔥🔥🔥 · **Time:** ~2 weeks

**Goal.** A new node syncs from genesis; a node on a losing fork switches cleanly.

**Concepts.** Headers-first sync · initial block download · checkpointing · reorg
depth limits · fork choice by cumulative work · orphan/ephemeral block handling.

**Theory.** Download and validate *headers* first (100 bytes each — you can sync a
million headers in seconds), verify the proof-of-work chain, then fetch bodies in
parallel from many peers. This makes a hostile peer unable to waste your bandwidth
on garbage bodies.

**Reorg algorithm:** find the common ancestor, walk back applying undo logs, walk
forward applying the new branch, return displaced transactions to the mempool.

```
   ...──A──B──C──D        (was canonical)
          ╲
           E──F──G──H     (more cumulative work -> becomes canonical)

   common ancestor = B; undo D, C; apply E, F, G, H; re-add C,D's txs to mempool
```

**Common mistakes.** Reorging without returning transactions to the mempool ·
unbounded reorg depth · trusting peer-supplied heights · applying a block before
fully validating its parent chain · not handling the "peer sends a valid block for
a chain you have never heard of" case.

**🏆 Challenge.** Force a 50-block reorg between two mining nodes and prove that
every transaction from the abandoned branch either reappears in the new chain or
returns to the mempool — none silently vanish.

---

## M11 — RPC, REST and the block explorer

**Difficulty:** 🔥🔥🔥 · **Time:** ~2 weeks

**Goal.** Query the chain from outside the node.

**Concepts.** JSON-RPC 2.0 · REST design · pagination · WebSocket subscriptions ·
rate limiting · the read/write API split · indexing vs archival nodes.

**Theory.** The RPC layer is the node's attack surface for the *authenticated*
world. Two rules: (1) read methods must never be able to influence consensus state
— enforced by the dependency graph; (2) anything unbounded needs pagination and a
cost limit, or one `getLogs` call takes the node down.

**Amounts are returned as strings**, always. JSON numbers are IEEE-754 doubles in
JavaScript and lose precision above 2⁵³ ≈ 9.0e15 — *below* our 1e16 supply cap. A
browser wallet reading a numeric balance would silently round.

**🏆 Challenge.** Build an explorer that shows live blocks over WebSocket, and
verify a merkle proof **client-side in the browser** — the light-client idea made
tangible.

---

## M12 — Multi-node testnet, Docker, observability

**Difficulty:** 🔥🔥🔥 · **Time:** ~1.5 weeks

**Goal.** A reproducible network you can break on purpose.

**Concepts.** Multi-stage Docker builds · deterministic genesis · seed nodes ·
Prometheus metrics · structured tracing · chaos testing.

**Metrics that matter.** Block height and lag · peer count and churn · mempool size
and eviction rate · block validation time (p50/p99) · reorg depth histogram · disk
and memory growth.

**🏆 Challenge.** `docker compose up` gives a 5-node network producing blocks. Then
run a chaos suite: kill nodes at random, add 500 ms latency, partition the network,
and show it always reconverges.

---

## M13 — The ZVM: a virtual machine for smart contracts

**Difficulty:** 🔥🔥🔥🔥🔥 · **Time:** ~5 weeks

**Goal.** Deterministic, metered, sandboxed execution of untrusted code.

**Concepts.** Stack machines vs register machines · bytecode design · gas metering ·
the halting problem and why gas exists · state access · reentrancy · precompiles ·
formal semantics.

**Theory.** Three hard requirements, in order:
1. **Determinism.** Every node must compute an identical result. No floats, no
   wall-clock time, no map iteration order, no uninitialised memory.
2. **Termination.** You cannot decide halting, so you *charge* for it. Gas makes
   every operation cost something; run out and execution reverts.
3. **Isolation.** A contract touches only its own storage, via explicit opcodes.

**Design decision: 64-bit words, not 256.** The EVM chose 256-bit words to make
Keccak and secp256k1 arithmetic natural, and pays for it on every single `ADD`.
Zavion uses 64-bit words with big-integer operations exposed as **precompiles** —
you pay the bignum cost only when you use it.

**Gas pricing must reflect real cost**, or you get a DoS vector. Ethereum's
underpriced `SLOAD`/`EXTCODESIZE` opcodes caused the 2016 Shanghai attacks and
required two emergency hard forks (EIP-150, EIP-1884). Price by measurement.

**🏆 Challenge.** Implement a token contract in raw ZVM bytecode, by hand. Nothing
teaches an instruction set like being its compiler.

---

## M14 — A language and compiler for the ZVM

**Difficulty:** 🔥🔥🔥🔥🔥 · **Time:** ~4 weeks

**Goal.** Write contracts in something humans can read.

**Concepts.** Lexing · recursive-descent / Pratt parsing · ASTs · symbol tables ·
type checking · IR · register allocation · optimisation passes · ABI encoding.

**Pipeline.**
```
source ─► lexer ─► tokens ─► parser ─► AST ─► resolver ─► typed AST
       ─► IR ─► optimiser ─► ZVM bytecode ─► ABI JSON
```

**Language design for safety.** Learn from Solidity's mistakes: default to checked
arithmetic; make external calls syntactically obvious (they are reentrancy points);
no silent type coercion; explicit visibility. Vyper and Move both exist because
Solidity's defaults caused real losses.

**🏆 Challenge.** Compile, deploy and call a working token contract end to end —
source file to on-chain state change.

---

## M15 — Token standards, SDK, DApps

**Difficulty:** 🔥🔥🔥 · **Time:** ~2 weeks

Fungible and non-fungible token standards (learn from ERC-20's flaws: the
approve/transferFrom race, missing return values, no transfer hooks) · a typed
client SDK · wallet connection · a working DApp.

**🏆 Challenge.** Ship a DApp a stranger can use without reading your code.

---

## M16 — Proof of Stake, staking, governance

**Difficulty:** 🔥🔥🔥🔥🔥 · **Time:** ~6 weeks

**Concepts.** BFT consensus · safety vs liveness · the CAP theorem applied to
blockchains · Tendermint and HotStuff · validator sets and epochs · slashing ·
nothing-at-stake · long-range attacks and weak subjectivity · delegation ·
on-chain governance · game theory and mechanism design.

**Theory.** Nakamoto consensus gives **probabilistic** finality (a block is never
*certain*, just exponentially unlikely to revert). BFT consensus gives
**deterministic** finality in a bounded number of rounds, at the cost of requiring
a known validator set and halting if more than 1/3 are offline. That is the real
trade: PoW chooses liveness, BFT chooses safety.

**Slashing** is what makes PoS work at all. Under PoW, mining a fork costs you
electricity. Under naive PoS, signing every fork is free — "nothing at stake."
Slashing makes equivocation destroy your capital, restoring the cost.

**🏆 Challenge.** Run a 10-validator network, make one equivocate deliberately, and
show it gets slashed and ejected automatically.

---

## M17 — Layer 2 and cross-chain

**Difficulty:** 🔥🔥🔥🔥🔥 · **Time:** ~4 weeks

State channels · optimistic rollups and fraud proofs · ZK rollups and validity
proofs · data availability · light clients · IBC-style bridges · the bridge
security problem (over $2.5B stolen from bridges — they are the single most
attacked component in the industry, because a bridge is a giant honeypot secured
by whatever its weakest verification step is).

**🏆 Challenge.** Build a light client that verifies Zavion headers, then a
one-way bridge that uses it. Then write an honest threat model explaining exactly
how your bridge could be robbed.

---

## M18 — Security, performance, mainnet

**Difficulty:** 🔥🔥🔥🔥🔥 · **Time:** ~6 weeks

Fuzzing (`cargo-fuzz` on every decoder) · differential testing against a second
implementation · property-based testing · formal specification of consensus rules ·
threat modelling · profiling and flamegraphs · parallel validation · database
tuning · a public testnet with real users · incident response · a genesis ceremony ·
key custody.

**Launch checklist.** Reproducible builds · signed releases · a documented and
*rehearsed* emergency-fork procedure · monitoring and alerting · a bug bounty ·
seed node infrastructure · a chain that has survived months of adversarial testnet.

**🏆 Challenge.** Run a public incentivised testnet. Pay people to break it. Fix
what they find. That is the only real audit.

---

## Part 5 — Timeline

| Phase | Milestones | Weeks | Cumulative |
|---|---|---|---|
| Foundations | M0–M2 | 4 | 4 |
| Ledger core | M3–M6 | 6 | 10 |
| Node internals | M7–M8 | 2.5 | 12.5 |
| Distributed system | M9–M10 | 5 | 17.5 |
| Interfaces | M11–M12 | 3.5 | 21 |
| Programmability | M13–M15 | 11 | 32 |
| Consensus v2 | M16 | 6 | 38 |
| Scale & ship | M17–M18 | 10 | 48 |

**~48 weeks at ~15 hours/week.** M0 and M1 are done, so you are at week 3.

Two honest notes. First, M9 (P2P) and M13 (VM) are where most such projects die —
budget emotional energy, not just time. Second, everything after M12 is optional
for a portfolio: a working L1 with P2P, sync, mining and an explorer is already
more than most blockchain engineers have built.

---

## Part 6 — Reading

### Books (in the order they become useful)
1. *Programming Bitcoin* — Jimmy Song. Builds Bitcoin from scratch in Python.
   The closest thing to this roadmap in book form. **Read during M0–M5.**
2. *Mastering Bitcoin* (3rd ed.) — Antonopoulos. The reference. **M3–M10.**
3. *Mastering Ethereum* — Antonopoulos & Wood. Accounts, EVM, gas. **M4, M13.**
4. *Designing Data-Intensive Applications* — Kleppmann. The best distributed
   systems book, blockchain or not. Chapters 5, 7, 8, 9. **M7–M10.**
5. *Rust for Rustaceans* — Gjengset. Take Rust from working to idiomatic. **Always.**
6. *Serious Cryptography* (2nd ed.) — Aumasson. **M1–M2.**
7. *Crafting Interpreters* — Nystrom. Free online. **M13–M14.**
8. *Engineering a Compiler* — Cooper & Torczon. **M14.**
9. *The Bitcoin Standard* / *Cryptoeconomics* — for tokenomics. **M16.**

### Papers (all freely available)
| Paper | Why | Milestone |
|---|---|---|
| Nakamoto, *Bitcoin* (2008) | 9 pages, start here | M0 |
| Back, *Hashcash* (2002) | Where PoW came from | M6 |
| Buterin, *Ethereum Whitepaper* + *Yellow Paper* | Accounts and the EVM, formally | M4, M13 |
| Eyal & Sirer, *Majority is not Enough* (2013) | Selfish mining: 51% is not the threshold | M6 |
| Heilman et al., *Eclipse Attacks on Bitcoin* (2015) | Why peer selection is security | M9 |
| Garay et al., *The Bitcoin Backbone Protocol* (2015) | Nakamoto consensus, rigorously | M10 |
| Castro & Liskov, *Practical BFT* (1999) | The BFT foundation | M16 |
| Buchman et al., *Tendermint / Latest Gossip on BFT* | Modern BFT in practice | M16 |
| Yin et al., *HotStuff* (2018) | Linear-communication BFT | M16 |
| Buterin & Griffith, *Casper FFG* | Finality gadgets, slashing | M16 |
| Laurie et al., *RFC 6962* | The merkle tree we actually use | M1 |
| Wuille, *BIP-340/341/342* | Tagged hashing, Schnorr, Taproot | M1 |
| Poon & Dryja, *Lightning Network* | State channels | M17 |
| *Curve25519* / *Ed25519* — Bernstein et al. | The signature scheme you deployed | M1 |
| Zcash, *ZIP-215* | Why Ed25519 verification must be pinned down | M1 |

### Repositories — read AFTER finishing the matching milestone
Reading these first will make you copy without understanding. Reading them after
turns them into a code review of your own work, which is where the learning is.

| After | Read | Look for |
|---|---|---|
| M1 | `dalek-cryptography/curve25519-dalek` | How constant-time code is actually written |
| M3 | `bitcoin/bitcoin` → `src/wallet/coinselection.cpp` | Branch-and-bound in production |
| M5 | `rust-bitcoin/rust-bitcoin` | Idiomatic Rust consensus types |
| M6 | `bitcoin/bitcoin` → `src/pow.cpp` | ~80 lines that secure $1T |
| M7 | `cberner/redb` | A B-tree with MVCC, readable |
| M8 | `paradigmxyz/reth` → `crates/transaction-pool` | The best-documented mempool in the industry |
| M10 | `paradigmxyz/reth` → `crates/stages` | Staged sync — a genuinely great design |
| M13 | `bluealloy/revm` | The cleanest EVM implementation anywhere |
| M13 | `wasmi-labs/wasmi` | An alternative VM design to compare against |
| M14 | `vyperlang/vyper` | A contract language that chose safety over features |
| M16 | `cometbft/cometbft` | Tendermint BFT in production |
| M16 | `sigp/lighthouse` | Ethereum consensus in Rust |
| M18 | `rust-fuzz/cargo-fuzz` | Fuzzing your own decoders |

**Read `reth` and `revm` most of all.** They are modern, Rust, well-documented, and
written by people who had the luxury of hindsight.

---

## Part 7 — The concept template

Every concept we cover gets these nine passes. Ask for any that I skip.

1. **Simple** — explain it to a smart friend with no background.
2. **Technical** — the precise mechanism.
3. **Analogy** — something physical you already understand.
4. **Mathematical intuition** — where maths is load-bearing, not decoration.
5. **ASCII diagram** — draw the data flow.
6. **Code** — the smallest thing that actually runs.
7. **Exercises** — build it, break it, measure it.
8. **Interview questions** — what a protocol team would probe.
9. **Production considerations** — what changes at scale, under attack, at 3am.

---

## Part 8 — Milestone 1 quiz

Answer these before we start M2. Say "quiz me" and I will mark them, correct what
is wrong, and only then unlock the next milestone.

**Cryptography**
1. Why does `tagged(tag, m)` hash the tag *twice* into a 64-byte prefix rather
   than just prepending the tag string?
2. You have `H(m)` and `len(m)` but not `m`. What can you compute, and why does
   that make `sha256(secret ‖ msg)` unusable as a MAC?
3. Why is Ed25519 signing deterministic, and what specific catastrophe does that
   prevent? Name a real incident.

**Consensus safety**
4. What exactly is the difference between `verify` and `verify_strict`, and why is
   choosing the wrong one a *chain split* rather than merely a bug?
5. Bitcoin duplicates the final hash on odd merkle levels. Describe the attack this
   enables, end to end.
6. A 64-byte transaction can be a valid internal merkle node in Bitcoin. What does
   an attacker do with that, and how does our design prevent it?

**Engineering**
7. Why is there no `impl Decode for Vec<T>` in `zavion-codec`? What breaks if you
   add one?
8. `0x81 0x00` decodes to 1 under a naive LEB128 decoder, as does `0x01`. Trace the
   full attack from that fact to a user losing money.
9. Why does `Amount` serialize to JSON as a *string*? What is the exact number
   above which it matters, and why that number?
10. Our merkle proofs do not store left/right directions. Where do they come from,
    and what class of forgery does deriving them make unrepresentable?

**Design judgement**
11. Solana uses the raw public key as the address. We hash it first. Give the
    strongest argument for *their* choice, then say why we chose differently.
12. Why is `overflow-checks = true` in our **release** profile? What is the
    failure mode we are choosing, and what are we choosing it over?

---

*Zavion Network. Next up: M2 — mnemonics and HD wallets.*
