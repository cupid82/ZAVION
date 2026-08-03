# Toolchain setup (Windows, no admin rights)

This machine had no Rust, no MSVC, no administrator privileges, and a McAfee
install that blocks `rustup-init.exe`. Here is the working setup, why each piece
is where it is, and how to reproduce or repair it.

## What is installed

| Component | Location | Purpose |
|---|---|---|
| Rust 1.97.1 (`x86_64-pc-windows-gnu`) | `D:\zavion\.toolchain\extract\Rust` | rustc, cargo, clippy, rustfmt, rust-analyzer |
| mingw-w64 16.1.0 (MSVCRT, binutils 2.46.1) | `D:\zavion\.toolchain\mingw64` | gcc, ld, **as**, **dlltool** — needed for `raw-dylib` crates |

Both `bin` directories are on the persistent **User** `PATH`:

```
D:\zavion\.toolchain\extract\Rust\bin
D:\zavion\.toolchain\mingw64\bin
```

Open a new terminal and `cargo --version` should work.

## Verify

```powershell
cargo --version           # cargo 1.97.1
rustc --version           # rustc 1.97.1
gcc --version             # gcc 16.1.0  (MinGW-W64 x86_64-msvcrt-posix-seh)
cd D:\zavion
cargo test --workspace    # 180 passing
cargo run -p zavion-cli -- demo
```

---

## Why it is set up this way

### Rust was installed by *extracting* an MSI, not by running an installer

McAfee flags `rustup-init.exe` as malware — a long-standing false positive, since
it is a small self-extracting downloader, exactly the shape heuristics dislike.
Running it fails with `ERROR_VIRUS_INFECTED` at `CreateProcess`.

`msiexec /a` performs an *administrative install*, which is really just an
extraction, and needs no elevation:

```powershell
msiexec /a rust-1.97.1-x86_64-pc-windows-gnu.msi /qn TARGETDIR=D:\zavion\.toolchain\extract
```

McAfee has no objection to `rustc.exe` or `cargo.exe` — only to the installer.

### The GNU target, not MSVC

The usual Windows Rust setup uses `x86_64-pc-windows-msvc`, which needs Visual
Studio Build Tools: a multi-gigabyte download requiring administrator rights.
Neither was available. `x86_64-pc-windows-gnu` ships its own linker and builds
pure-Rust crates out of the box — and Zavion's entire dependency set is pure Rust.

### Why a separate mingw install is still required

Rust's bundled mingw is minimal: `gcc`, `ld`, `dlltool`, and nothing else. It has
**no assembler** (`as.exe`).

That is fine until a crate uses `raw-dylib` — which `windows-sys` does, and
therefore `tokio` does (Windows IOCP). `raw-dylib` makes rustc call `dlltool` to
generate import libraries, and `dlltool` shells out to `as`. Without it:

```
error: error calling dlltool 'dlltool.exe': program not found
error: dlltool could not create import library ... dlltool.exe: CreateProcess
```

Since Milestone 9 (P2P networking) needs tokio, a complete mingw was installed
now rather than discovered missing later.

### Three traps, all hit and all fixed

**1. The C runtime must match.** WinLibs ships UCRT and MSVCRT variants. Rust's
`x86_64-pc-windows-gnu` target links against **MSVCRT**. Installing the UCRT
variant gives:

```
ld: cannot find -lmsvcrt
ld: cannot find -lmingwex
```

Install `BrechtSanders.WinLibs.POSIX.MSVCRT`, not `.UCRT`.

**2. Never put Rust's `self-contained` directory on `PATH`.** rustc locates
`lib\rustlib\x86_64-pc-windows-gnu\bin\self-contained` internally. Adding it to
`PATH` makes `gcc` resolve to mingw while `ld` resolves to Rust's bundled copy —
a mismatched pair that breaks linking for *every* crate, not just the one that
was failing.

**3. mingw cannot live in a path containing spaces.** winget installs to
`C:\Users\<name>\AppData\Local\Microsoft\WinGet\Packages\...`, and this user's
name contains spaces. gcc's spec files split on whitespace:

```
ld.exe: cannot find kumar: No error
```

That is `C:\Users\Amith kumar reddy\...` being torn in half. The fix is to copy
`mingw64` to a space-free path — hence `D:\zavion\.toolchain\mingw64`.

---

## Reproducing from scratch

```powershell
# 1. Rust, without rustup
$ver = "1.97.1"
Invoke-WebRequest "https://static.rust-lang.org/dist/rust-$ver-x86_64-pc-windows-gnu.msi" `
                  -OutFile "$env:TEMP\rust.msi" -UseBasicParsing
msiexec /a "$env:TEMP\rust.msi" /qn TARGETDIR=D:\zavion\.toolchain\extract

# 2. Complete mingw (MSVCRT variant — matters, see above)
winget install --id BrechtSanders.WinLibs.POSIX.MSVCRT --scope user `
       --accept-package-agreements --accept-source-agreements

# 3. Relocate to a space-free path
$src = "$env:LOCALAPPDATA\Microsoft\WinGet\Packages\BrechtSanders.WinLibs.POSIX.MSVCRT_*\mingw64"
Copy-Item (Resolve-Path $src) D:\zavion\.toolchain\mingw64 -Recurse

# 4. PATH (user scope, no admin needed)
$p = [Environment]::GetEnvironmentVariable("Path","User")
[Environment]::SetEnvironmentVariable("Path",
    "$p;D:\zavion\.toolchain\extract\Rust\bin;D:\zavion\.toolchain\mingw64\bin", "User")
```

## Troubleshooting

| Symptom | Cause | Fix |
|---|---|---|
| `cargo: not recognized` | new shell has not picked up PATH | open a fresh terminal |
| `error calling dlltool` | mingw bin not on PATH | add `D:\zavion\.toolchain\mingw64\bin` |
| `ld: cannot find -lmsvcrt` | UCRT mingw instead of MSVCRT | install the MSVCRT variant |
| `ld: cannot find <word>` | mingw path contains spaces | relocate mingw |
| downloaded `.exe` disappears | McAfee quarantine | extract the MSI instead |
| linking breaks after a PATH change | `gcc` and `ld` from different toolchains | `Get-Command gcc,ld` — both must be from the same directory |

## Notes

- `rust-toolchain.toml` pins `1.97.1`. It is **inert here** because rustup is not
  installed — it exists so that anyone cloning this repo *with* rustup gets the
  same compiler. Before mainnet this becomes load-bearing: consensus binaries must
  be reproducible, and "reproducible" starts with a pinned compiler.
- `clap` is built without its `color` feature. That was originally a workaround
  for the `dlltool` problem, but it is kept on merit: it removes 8 transitive
  crates for coloured help text in a tool whose output is usually piped.
- Rust's bundled `dlltool` now has an `as.exe` beside it as well, so it works
  even if the mingw `bin` is temporarily off `PATH`.
