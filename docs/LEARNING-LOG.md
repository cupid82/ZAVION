# Zavion — Build & Learning Log

An honest record of what exists, why it is shaped the way it is, and what went
wrong along the way. Written as we build, not reconstructed afterwards.

---

## Session 1 — Environment, M0, M1

**Result:** 180 tests passing. A working `zavion` binary. Four crates.

```
crates/zavion-primitives   76 tests   Hash256, U256, Amount, Address, bech32m, targets
crates/zavion-codec        30 tests   canonical consensus serialization
crates/zavion-crypto       71 tests   SHA-256, merkle, Ed25519, keystore
crates/zavion-cli           3 tests   the `zavion` binary
```

---

## Part 1 — Getting a toolchain (harder than expected)

This took longer than the cryptography did. Recording it because environment
problems are real engineering, and because the same wall will be hit by anyone
following along on Windows.

**What went wrong, in order:**

1. **No Rust, no MSVC, no admin rights.** The standard Windows Rust path
   (`rustup` + Visual Studio Build Tools) needs a 6 GB download and administrator
   privileges. Neither was available.

2. **McAfee blocked `rustup-init.exe`.** The download succeeded (14 MB verified),
   then the file vanished. Windows Defender turned out to be *stopped* — McAfee
   had taken over. Running the binary gave `ERROR_VIRUS_INFECTED` at
   `CreateProcess`. `rustup-init` is a well-known McAfee false positive; it is a
   small self-extracting downloader, which is exactly the shape heuristics flag.

   **Lesson:** when a file disappears seconds after a successful write, that is
   antivirus quarantine, not a disk or permission error. And check *which* AV is
   active — `Get-MpComputerStatus` reported Defender disabled, which was the clue
   that a third-party product was in charge.

3. **Solution: skip the installer entirely.** `msiexec /a` performs an
   *administrative install* — which is really just an extraction — and needs no
   elevation. The official `rust-1.97.1-x86_64-pc-windows-gnu.msi` unpacked to a
   portable toolchain with `rustc`, `cargo`, `clippy`, `rustfmt`,
   `rust-analyzer` and a bundled mingw linker. McAfee did not object to
   `rustc.exe` — only to the installer.

4. **The GNU toolchain choice.** Without MSVC, the target is
   `x86_64-pc-windows-gnu`, which ships its own linker. That works for pure-Rust
   crates, and our entire stack is pure Rust. It cost us one thing, described next.

5. **`dlltool` and the incomplete mingw.** `clap`'s colour support pulls in
   `windows-sys`, which uses `raw-dylib`, which needs `dlltool` to generate import
   libraries — and `dlltool` shells out to the GNU assembler `as`, which the Rust
   MSI does not ship.

   Two responses, and the difference between them matters:
   - **Tactical:** turn off `clap`'s `color` feature. This removed 8 transitive
     crates for something worthless in a tool whose output is usually piped. That
     is not a workaround, it is a better dependency graph.
   - **Strategic:** `tokio` will need `windows-sys` at Milestone 9, so a complete
     mingw is required eventually. Installed WinLibs via `winget --scope user`.

6. **Two mistakes I made fixing it, both instructive.**
   - Installed the **UCRT** WinLibs variant first. Rust's `x86_64-pc-windows-gnu`
     target links against **MSVCRT**. Mixing them gave `ld: cannot find -lmsvcrt`.
     A C runtime is not an implementation detail you can mix and match.
   - Added Rust's internal `self-contained` directory to `PATH`. rustc finds that
     directory on its own; putting it on `PATH` meant `gcc` resolved to WinLibs
     while `ld` resolved to Rust's bundled one — a mismatched pair that broke
     linking for the *whole project*, not just the failing crate.

   **Lesson:** when a build breaks after a "fix", check whether the fix changed
   tool *resolution* and not just tool *availability*. And verify a fix against
   the thing that was already working, not only against the thing that was broken.

7. **The final wall: spaces in paths.** With WinLibs on `PATH`, linking failed
   with `ld.exe: cannot find kumar`. The install path is
   `C:\Users\Amith kumar reddy\...` and mingw's gcc spec files split on
   whitespace. Fixed by relocating mingw to `D:\zavion\.toolchain\mingw64`.

**Current state:** `PATH` contains only `D:\zavion\.toolchain\extract\Rust\bin`,
which builds and tests the whole workspace cleanly. See
[TOOLCHAIN.md](TOOLCHAIN.md) for the exact setup and the `windows-sys` recipe for
when tokio arrives.

---

## Part 2 — What got built, and the reasoning

### `zavion-primitives`

The vocabulary. No crypto, no I/O, no async — so a future WASM light client can
link it without dragging in a database.

| Type | Notable decision |
|---|---|
| `Hash256` | Displayed in **natural byte order**. Bitcoin displays hashes reversed, which has caused endianness bugs in every third-party library for 17 years. One representation, never flipped. |
| `U256` | Hand-written, 4×`u64` limbs. `Ord` is implemented manually because deriving it would compare the *least* significant limb first — silently breaking `hash <= target`. |
| `CompactTarget` | Bitcoin's `nBits`. Round-trips exactly for normalised values and *not* for denormalised ones; there is a test documenting that so nobody "fixes" it later. |
| `Amount` | `u64` zeps. No `Add`/`Sub` impls at all — every operation is `checked_*` and the caller must handle overflow. Serialises to JSON as a **string**. |
| `Address` | 32-byte payload, not 20. 160-bit addresses give only 80-bit collision resistance. |
| `bech32m` | Written from scratch. |

**Three things I learned writing this:**

- **The `2^256` identity.** Chain work is `2^256 / (target+1)`, which does not fit
  in a `U256`. Bitcoin's trick is `(~target)/(target+1) + 1`. The general lesson is
  bigger than the formula: when a quantity overflows your word size, look for an
  algebraic identity before reaching for a wider integer.

- **Why amounts must be JSON strings.** JSON numbers are IEEE-754 doubles in
  JavaScript, exact only up to 2⁵³ ≈ 9.0e15. Our supply cap is 1e16 — *above* that
  line. A browser wallet reading a numeric balance would silently round. The cap
  and the precision limit are close enough that you have to actually check.

- **The compact-target sign bit.** `0x00800000` in the mantissa is a sign bit,
  inherited from OpenSSL's signed-bignum encoding. Encode a target whose top
  mantissa byte is ≥ 0x80 without normalising, and it decodes as negative.

### `zavion-codec`

Canonical serialization. The rule is a bijection: exactly one byte string per
value, exactly one value per byte string, no exceptions.

The reasoning that makes this the foundation of everything else:

```
txid = H(serialize(tx))
```

Two encodings ⇒ two identities. An attacker re-encodes one varint non-minimally
and rebroadcasts; both are valid; theirs confirms under an id you never saw; your
wallet thinks the payment failed and retries; you pay twice. That is transaction
malleability, and it is the technical core of the Mt. Gox story.

So `0x81 0x00` (a non-minimal `1`) is **rejected**, and a decode with trailing
bytes is **rejected**. Both are the same attack arriving by different doors.

**The single most important function in the crate** is `Reader::checked_len`. The
classic remote-OOM is:

```rust
let n = read_varint(r)?;           // attacker sends 0xffffffffffffffff
let mut v = Vec::with_capacity(n); // node tries to allocate 18 exabytes
```

Ten bytes on the wire, one dead node. There is deliberately **no** blanket
`impl Decode for Vec<T>`, because such an impl has nowhere to express a bound and
would become an allocation bomb the first time anyone used it on network data.

**Why not serde/bincode/protobuf/JSON:** none guarantee a bijection, and bincode
ties the wire format to Rust `enum` *declaration order* — so reordering two
variants during a refactor is a hard fork no reviewer would notice. Writing
encodings by hand creates friction, and here the friction is the feature.

### `zavion-crypto`

**SHA-256 twice.** `sha256_ref.rs` implements it from scratch; production uses the
audited `sha2` crate; the test suite runs both against each other across every
padding boundary and 2000 pseudorandom inputs. Two independent implementations
agreeing is evidence; one implementation agreeing with itself is not.

Rolling your own crypto for *deployment* is reckless. Rolling your own for
*understanding* and then deploying the audited one is how you actually learn it.

**Domain separation** — `tagged(tag, m) = SHA256(SHA256(tag) ‖ SHA256(tag) ‖ m)`.
The doubled tag hash is exactly 64 bytes = one compression block, which is what
makes length extension impossible for free. Eight tags are registered in one place;
a test asserts they are unique and that identical input under different tags gives
different digests.

**The merkle tree deviates from Bitcoin in two ways, both deliberate:**

1. Leaves and branches use different tags. Bitcoin hashes them identically, and a
   txid is 32 bytes, so an internal node's preimage is 64 bytes — and a 64-byte
   *transaction* is constructible. That lets an attacker hand a light client a
   proof for a transaction that was never in the block.
2. Odd nodes are not duplicated. Bitcoin's duplication makes `[a,b,c]` and
   `[a,b,c,c]` share a root, so an attacker can produce a malformed twin of a valid
   block with the same hash; nodes cache the hash as invalid and then reject the
   honest block too. That is CVE-2012-2459, a network-wide DoS that sat
   undiscovered for three years.

**The highest-stakes line in the whole milestone** is `verify_strict`. "Ed25519" is
not one algorithm — implementations disagree about small-order public keys,
non-canonical `S` values, and cofactored vs cofactorless verification. In an
ordinary application that is trivia. In consensus, node A accepting what node B
rejects **partitions the network permanently**. Zcash wrote an entire specification
(ZIP-215) to pin down one answer. We use `verify_strict` everywhere, and the only
verification function the crate exposes is the strict one.

**Keystore.** Argon2id + ChaCha20-Poly1305, with all metadata bound into the
AEAD's associated data. That last part is the non-obvious one: KDF parameters must
sit in the file in plaintext or you could not derive the key to decrypt — so an
attacker can edit them. Rewriting `m_cost` from 64 MiB to 8 KiB and waiting for you
to unlock gives them a feasible offline attack. Authenticating the metadata makes
that fail closed. Real keystore formats have shipped without this.

The AAD is built with **length-prefixed fields**, because `"ab"+"c"` and
`"a"+"bc"` concatenate identically — the same canonicity reasoning as the codec,
showing up in a completely different place.

---

## Part 3 — Where I was wrong

The useful part of the log.

### 1. I mistyped a BIP-350 test vector and briefly blamed my code

`abcdef1l7aum6echk45nj3s0wdvt2fg8x9yrzpqzd` failed my checksum. Six other vectors
passed, so the arithmetic was probably fine — but "probably" is not good enough for
a checksum.

Instead of adjusting the code to match the string, I made the code prove itself
against an **independent** vector set: the same `polymod` and `hrp_expand`, checked
against BIP-173's original-bech32 strings with constant `1` instead of
`0x2bc830a3`. All six passed with residue exactly `1`. The arithmetic was correct.

Then I had the encoder *reconstruct* the disputed vector from its description
(the charset in reverse order) and it produced
`abcdef1l7aum6echk45nj3s0wdvt2fg8x9yrzpqzd3ryx` — my string with the last four
checksum characters missing. I had truncated it.

That reconstruction is now a permanent test, because it ties the implementation to
the specification without trusting a copy-pasted constant.

**Lesson:** when your code disagrees with a remembered constant, get a second
independent source of truth before touching either. Never "fix" verified code to
match an unverified expectation.

### 2. I conflated two layers of the bech32m spec

The same failure exposed a real design flaw. bech32m is two specifications stacked:

```
Layer 2   bytes  <-> 5-bit groups     (base32 packing + padding rules)
Layer 1   5-bit groups <-> string     (charset + BCH checksum)
```

My `decode` fused them, so it could not express "valid bech32m string that is not a
valid encoding of any byte string" — which several official vectors are. A fused
decoder fails those vectors, and its author is then tempted to relax the padding
rule to make them pass. That would reintroduce **address malleability**: multiple
strings decoding to the same address.

Split into `decode_5bit` (checksum) and `decode` (checksum + bytes). The test
demonstrating the difference now *constructs* its examples rather than remembering
them.

### 3. A test taught me something about merkle proofs I did not know

I asserted that changing `proof.total` from 16 to 15 must break verification. It
did not — and I was initially sure that was a bug.

It is not. `total` affects verification through exactly one channel: the sequence
of left/right decisions it implies for `index`. Leaf 5 of a 16-leaf tree lives in
the left subtree covering leaves 0..8, and that subtree is byte-for-byte identical
whether the whole tree has 15 or 16 leaves.

Then I guessed a second example (leaf 12) and **was wrong again** for the same
reason. So I stopped guessing and made the test *derive* the rule: for every
claimed total, verification succeeds **iff** the implied path shape matches.

This is not a forgery vector — verification still recomputes the real root, so
nothing outside the committed tree can be proven. But it means `total` is **not
attested data**. Code that needs a transaction count must read it from the block
header, which proof-of-work commits to. That is a genuine security property I only
learned because a test failed and I did not paper over it.

**Lesson:** two wrong guesses in a row is the signal to stop asserting and start
computing.

### 4. A test caught a parameter inconsistency

`MAX_TXS_PER_BLOCK = 40_000` with a 4 MiB block and a 100-byte minimum transaction
means the *count* limit binds at 4,000,000 bytes — before the byte limit. The count
was silently the real block-size rule.

Fixed by **deriving** it: `MAX_TXS_PER_BLOCK = MAX_BLOCK_SIZE / MIN_TX_SIZE`. Two
limits on the same resource must agree, and the only way to guarantee agreement is
to compute one from the other.

### 5. A naming collision that was really a design smell

`Address::encode(hrp)` (bech32m string) shadowed the `Encode::encode` trait
(consensus bytes). Rust picks the inherent method, so the codec silently called the
wrong one — a compile error here, but the *category* is frightening: two different
encodings sharing one verb, in code that decides who owns money.

Renamed to `to_bech32` / `from_bech32`. "Which encode?" must never have an
ambiguous answer.

---

## Part 4 — Things worth internalising

1. **Canonicity is a security property, not a style preference.** It showed up
   three separate times — varints, merkle proofs, and the keystore AAD — in three
   unrelated parts of the system. Once you see the pattern (*ambiguous encoding ⇒
   ambiguous identity ⇒ exploitable*) you start finding it everywhere.

2. **Never allocate on the strength of a number an attacker chose.**

3. **Domain-separate everything.** It is nearly free and it eliminates a whole
   class of attack you would otherwise have to reason about case by case.

4. **Tests should derive properties, not assert remembered constants.** Every test
   that failed in this session failed because *I* was wrong, not the code. The ones
   that taught me something were the ones I rewrote to compute the expected answer.

5. **Prefer failing closed.** `overflow-checks = true` in release means a node
   halts rather than inflating the money supply. Halting is recoverable; inflation
   is not.

6. **The environment is part of the engineering.** Half this session went on a
   toolchain. That is normal, and working around it *badly* (weakening a
   dependency, disabling a check) would have cost far more later.

---

## Part 5 — Open items

| Item | Status | When it matters |
|---|---|---|
| `windows-sys` / `raw-dylib` builds | mingw relocated to a space-free path; see [TOOLCHAIN.md](TOOLCHAIN.md) | M9 (tokio) |
| True Ed25519 batch verification | `verify_all` is an honest loop with the real algorithm documented; ~2× speedup available | M12 (perf) |
| BIP-39 / SLIP-0010 HD wallets | not started | M2 (next) |
| Cached Ed25519 key expansion | `SecretKey` stores only the seed and re-expands per signature — right for a wallet, wrong for a validator | M16 |
| Pinned `rust-toolchain.toml` | not yet pinned to an exact version | before mainnet — consensus builds must be reproducible |

---

## Next: Milestone 2

Mnemonics and HD wallets. The interesting part is that **BIP-32 does not work with
Ed25519** — its non-hardened derivation relies on `pubkey(a+b) = pubkey(a) +
pubkey(b)`, and Ed25519 clamps its scalars, destroying that linearity. SLIP-0010 is
the answer, and the consequence is that Zavion cannot have xpub-style watch-only
address generation. That is a real trade-off to be able to defend.

Before starting: the Milestone 1 quiz in
[00-MASTER-ROADMAP.md](00-MASTER-ROADMAP.md#part-8--milestone-1-quiz).
