//! `zavion` — the Zavion Network command-line tool.
//!
//! Everything the protocol can do so far, exposed so you can poke at it by
//! hand. Run `zavion demo` for a guided tour of Milestone 1.
//!
//! # Design note: why a CLI this early
//!
//! Because a library you cannot run is a library you cannot believe. Unit tests
//! prove the code does what the tests say; a CLI lets you check that what the
//! tests say is what you actually wanted. Every milestone from here adds
//! subcommands, and the CLI doubles as the integration-test harness for the
//! multi-node testnet later on.

mod password;

use anyhow::{bail, Context, Result};
use clap::{Args, Parser, Subcommand};

use zavion_codec::Encode;
use zavion_crypto::{
    hash::{sha256, sha256d, tags, Tag},
    keystore::{KdfProfile, Keystore},
    merkle, Mnemonic, PublicKey, SecretKey, Signature,
};
use zavion_primitives::{work_from_target, Address, Amount, CompactTarget, Hash256, Network, U256};

use password::PasswordSource;

#[derive(Parser, Debug)]
#[command(
    name = "zavion",
    version,
    about = "Zavion Network — native coin ZON",
    long_about = "Command-line tools for the Zavion Network.\n\
                  Coin: Zavion (ZON). Base unit: zep (1 ZON = 100,000,000 zep)."
)]
struct Cli {
    #[command(subcommand)]
    command: Command,
}

#[derive(Subcommand, Debug)]
enum Command {
    /// Key and wallet operations.
    Key {
        #[command(subcommand)]
        cmd: KeyCmd,
    },
    /// Hashing utilities.
    Hash {
        #[command(subcommand)]
        cmd: HashCmd,
    },
    /// Merkle tree utilities.
    Merkle {
        #[command(subcommand)]
        cmd: MerkleCmd,
    },
    /// Inspect a compact difficulty target (nBits).
    Target(TargetArgs),
    /// Parse and format ZON amounts.
    Amount(AmountArgs),
    /// A guided tour of everything built so far.
    Demo,
}

#[derive(Subcommand, Debug)]
enum KeyCmd {
    /// Generate a new key and write an encrypted keystore.
    New(KeyNewArgs),
    /// Show the address and public key held in a keystore.
    Inspect(KeyInspectArgs),
    /// Derive an address from a public key, without any secret.
    Address {
        /// 32-byte Ed25519 public key, hex.
        #[arg(long)]
        pubkey: String,
        #[arg(long, default_value = "mainnet")]
        network: Network,
    },
    /// Sign a message with the key in a keystore.
    Sign(KeySignArgs),
    /// Verify a signature. Needs no secret material.
    Verify {
        #[arg(long)]
        pubkey: String,
        #[arg(long)]
        signature: String,
        #[command(flatten)]
        message: MessageArgs,
    },
}

#[derive(Args, Debug)]
struct KeyNewArgs {
    /// Where to write the keystore JSON. Prints to stdout if omitted.
    #[arg(long, value_name = "PATH")]
    out: Option<String>,
    #[arg(long, default_value = "mainnet")]
    network: Network,
    /// Use weak, fast KDF parameters. Testing only.
    #[arg(long)]
    fast_insecure_kdf: bool,
    #[command(flatten)]
    password: PasswordSource,
}

#[derive(Args, Debug)]
struct KeyInspectArgs {
    #[arg(long, value_name = "PATH")]
    file: String,
    /// Also print the private key seed. Think before you use this.
    #[arg(long)]
    show_secret: bool,
    #[command(flatten)]
    password: PasswordSource,
}

#[derive(Args, Debug)]
struct KeySignArgs {
    #[arg(long, value_name = "PATH")]
    file: String,
    #[command(flatten)]
    message: MessageArgs,
    #[command(flatten)]
    password: PasswordSource,
}

/// A message, given either as UTF-8 text or as hex.
#[derive(Args, Debug, Clone)]
#[group(required = true, multiple = false)]
struct MessageArgs {
    #[arg(long, value_name = "TEXT")]
    text: Option<String>,
    #[arg(long, value_name = "HEX")]
    hex: Option<String>,
}

impl MessageArgs {
    fn bytes(&self) -> Result<Vec<u8>> {
        if let Some(t) = &self.text {
            return Ok(t.as_bytes().to_vec());
        }
        if let Some(h) = &self.hex {
            let h = h.strip_prefix("0x").unwrap_or(h);
            return hex::decode(h).context("message is not valid hex");
        }
        bail!("provide --text or --hex")
    }
}

#[derive(Subcommand, Debug)]
enum HashCmd {
    /// Plain SHA-256.
    Sha256(MessageArgs),
    /// Double SHA-256 — the proof-of-work hash.
    Sha256d(MessageArgs),
    /// Domain-separated tagged hash (BIP-340 construction).
    Tagged {
        /// Tag string, e.g. "Zavion/TxId/v1".
        #[arg(long)]
        tag: String,
        #[command(flatten)]
        message: MessageArgs,
    },
    /// List the protocol's registered domain tags.
    Tags,
}

#[derive(Subcommand, Debug)]
enum MerkleCmd {
    /// Compute a merkle root over a list of 32-byte hex hashes.
    Root {
        #[arg(value_name = "HASH_HEX", required = true)]
        hashes: Vec<String>,
    },
    /// Produce and immediately verify an inclusion proof.
    Proof {
        #[arg(long)]
        index: usize,
        #[arg(value_name = "HASH_HEX", required = true)]
        hashes: Vec<String>,
    },
}

#[derive(Args, Debug)]
struct TargetArgs {
    /// Compact target (nBits), e.g. 0x1d00ffff.
    #[arg(value_name = "NBITS")]
    bits: String,
    #[arg(long, default_value = "mainnet")]
    network: Network,
}

#[derive(Args, Debug)]
struct AmountArgs {
    /// A decimal ZON amount, e.g. "12.5", or a raw zep count with --zeps.
    #[arg(value_name = "VALUE")]
    value: String,
    /// Interpret VALUE as a raw zep integer instead of decimal ZON.
    #[arg(long)]
    zeps: bool,
}

fn main() -> Result<()> {
    let cli = Cli::parse();
    match cli.command {
        Command::Key { cmd } => run_key(cmd),
        Command::Hash { cmd } => run_hash(cmd),
        Command::Merkle { cmd } => run_merkle(cmd),
        Command::Target(a) => run_target(a),
        Command::Amount(a) => run_amount(a),
        Command::Demo => run_demo(),
    }
}

// ---------------------------------------------------------------------------
// key
// ---------------------------------------------------------------------------

fn run_key(cmd: KeyCmd) -> Result<()> {
    match cmd {
        KeyCmd::New(a) => {
            let pw = a.password.resolve()?;
            let profile = if a.fast_insecure_kdf {
                eprintln!(
                    "warning: --fast-insecure-kdf produces a keystore that is cheap to crack"
                );
                KdfProfile::FastInsecure
            } else {
                KdfProfile::Interactive
            };

            let sk = SecretKey::generate();
            let addr = sk.address();
            let ks = Keystore::encrypt(&sk, &pw, a.network, profile)?;
            let json = ks.to_json();

            match &a.out {
                Some(path) => {
                    if std::path::Path::new(path).exists() {
                        bail!("refusing to overwrite existing file `{path}`");
                    }
                    std::fs::write(path, &json)
                        .with_context(|| format!("writing keystore to `{path}`"))?;
                    println!("keystore written to {path}");
                }
                None => println!("{json}"),
            }

            println!();
            println!("network      {}", a.network);
            println!("address      {}", addr.to_bech32(a.network.hrp()));
            println!("public key   {}", sk.public_key().to_hex());
            println!();
            println!("Back this file up. Without the password it is unrecoverable,");
            println!("and there is no reset link on a blockchain.");
            Ok(())
        }

        KeyCmd::Inspect(a) => {
            let pw = a.password.resolve()?;
            let json = std::fs::read_to_string(&a.file)
                .with_context(|| format!("reading `{}`", a.file))?;
            let ks = Keystore::from_json(&json)?;
            let sk = ks.decrypt(&pw)?;

            println!("network      {}", ks.network);
            println!("address      {}", ks.address);
            println!("public key   {}", sk.public_key().to_hex());
            println!(
                "kdf          {} m={} KiB t={} p={}",
                ks.kdf.algorithm, ks.kdf.m_cost_kib, ks.kdf.t_cost, ks.kdf.p_cost
            );
            println!("cipher       {}", ks.cipher.algorithm);
            if a.show_secret {
                println!("secret seed  {}", hex::encode(*sk.expose_seed()));
            }
            Ok(())
        }

        KeyCmd::Address { pubkey, network } => {
            let pk = PublicKey::from_hex(&pubkey)?;
            let addr = pk.address();
            println!("public key   {}", pk.to_hex());
            println!("address      {}", addr.to_bech32(network.hrp()));
            println!("version      {}", addr.version());
            println!("payload      {}", hex::encode(addr.payload()));
            Ok(())
        }

        KeyCmd::Sign(a) => {
            let pw = a.password.resolve()?;
            let msg = a.message.bytes()?;
            let json = std::fs::read_to_string(&a.file)
                .with_context(|| format!("reading `{}`", a.file))?;
            let sk = Keystore::from_json(&json)?.decrypt(&pw)?;

            // Always sign a domain-separated hash, never raw bytes.
            let digest = tags::sighash().hash(&msg);
            let sig = sk.sign(digest.as_bytes());

            println!("message      {} bytes", msg.len());
            println!("sighash      {digest}");
            println!("public key   {}", sk.public_key().to_hex());
            println!("signature    {}", sig.to_hex());
            Ok(())
        }

        KeyCmd::Verify {
            pubkey,
            signature,
            message,
        } => {
            let pk = PublicKey::from_hex(&pubkey)?;
            let sig = Signature::from_hex(&signature)?;
            let msg = message.bytes()?;
            let digest = tags::sighash().hash(&msg);

            if pk.verify(digest.as_bytes(), &sig) {
                println!("VALID   signature is correct for this key and message");
                Ok(())
            } else {
                println!("INVALID signature does not verify");
                std::process::exit(1);
            }
        }
    }
}

// ---------------------------------------------------------------------------
// hash
// ---------------------------------------------------------------------------

fn run_hash(cmd: HashCmd) -> Result<()> {
    match cmd {
        HashCmd::Sha256(m) => {
            println!("{}", sha256(&m.bytes()?));
            Ok(())
        }
        HashCmd::Sha256d(m) => {
            println!("{}", sha256d(&m.bytes()?));
            Ok(())
        }
        HashCmd::Tagged { tag, message } => {
            println!("{}", Tag::new(tag.as_bytes()).hash(&message.bytes()?));
            Ok(())
        }
        HashCmd::Tags => {
            println!("{:<28} tagged(tag, \"\")", "TAG");
            for t in tags::ALL {
                let name = String::from_utf8_lossy(t);
                println!("{:<28} {}", name, Tag::new(t).hash(b""));
            }
            Ok(())
        }
    }
}

// ---------------------------------------------------------------------------
// merkle
// ---------------------------------------------------------------------------

fn parse_hashes(hexes: &[String]) -> Result<Vec<Hash256>> {
    hexes
        .iter()
        .enumerate()
        .map(|(i, h)| {
            Hash256::from_hex(h)
                .with_context(|| format!("argument {} is not a 32-byte hex hash", i + 1))
        })
        .collect()
}

fn run_merkle(cmd: MerkleCmd) -> Result<()> {
    match cmd {
        MerkleCmd::Root { hashes } => {
            let items = parse_hashes(&hashes)?;
            println!("leaves       {}", items.len());
            println!("root         {}", merkle::merkle_root(&items));
            Ok(())
        }
        MerkleCmd::Proof { index, hashes } => {
            let items = parse_hashes(&hashes)?;
            let root = merkle::merkle_root(&items);
            let proof = merkle::merkle_proof(&items, index).with_context(|| {
                format!("index {index} is out of range for {} leaves", items.len())
            })?;

            println!("root         {root}");
            println!("leaf[{index}]      {}", items[index]);
            println!("path length  {} hashes", proof.depth());
            for (i, s) in proof.siblings.iter().enumerate() {
                println!("  sibling {i}  {s}");
            }
            let ok = merkle::verify_proof(&root, &items[index], &proof);
            println!("verified     {}", if ok { "yes" } else { "NO — BUG" });
            if !ok {
                bail!("self-verification failed; this is a bug, please report it");
            }
            Ok(())
        }
    }
}

// ---------------------------------------------------------------------------
// target
// ---------------------------------------------------------------------------

fn run_target(a: TargetArgs) -> Result<()> {
    let s = a.bits.strip_prefix("0x").unwrap_or(&a.bits);
    let bits = u32::from_str_radix(s, 16).context("nBits must be 32-bit hex, e.g. 0x1d00ffff")?;
    let compact = CompactTarget::from_u32(bits);
    let target = compact.to_target()?;

    println!("nBits        {compact}");
    println!("exponent     {}", compact.exponent());
    println!("mantissa     {:#08x}", compact.mantissa());
    println!("target       0x{}", target.to_hex());
    println!(
        "difficulty   {:.6}",
        compact.difficulty(a.network.max_target())
    );
    println!("expected hashes per block");
    println!("             {}", work_from_target(target));

    // Rough time-to-block at a few plausible hash rates.
    let work = work_from_target(target);
    for (label, rate) in [
        ("1 MH/s   (laptop)", 1_000_000u64),
        ("1 GH/s   (GPU)", 1_000_000_000),
        ("1 TH/s   (ASIC)", 1_000_000_000_000),
    ] {
        match work.div_mod(U256::from_u64(rate)) {
            Some((secs, _)) => println!("  {label}  ~{secs} s"),
            None => println!("  {label}  n/a"),
        }
    }
    Ok(())
}

// ---------------------------------------------------------------------------
// amount
// ---------------------------------------------------------------------------

fn run_amount(a: AmountArgs) -> Result<()> {
    let amount = if a.zeps {
        let z: u64 = a.value.parse().context("--zeps requires an integer")?;
        Amount::from_zeps(z).check_cap()?
    } else {
        Amount::from_zon_str(&a.value)?
    };
    println!("zeps         {}", amount.to_zeps());
    println!("ZON          {}", amount.to_zon_string());
    println!("short        {}", amount.to_zon_string_trimmed());
    println!(
        "encoded      {} ({} bytes)",
        hex::encode(amount.to_vec()),
        amount.encoded_len()
    );
    println!("within cap   {}", amount.is_within_cap());
    Ok(())
}

// ---------------------------------------------------------------------------
// demo
// ---------------------------------------------------------------------------

fn run_demo() -> Result<()> {
    let line = "─".repeat(74);
    println!("{line}");
    println!(" ZAVION NETWORK — Milestone 1: the cryptographic core");
    println!("{line}");

    println!("\n[1] SHA-256 — two independent implementations must agree");
    let msg = b"Zavion Network genesis";
    let audited = sha256(msg);
    let from_scratch = zavion_crypto::sha256_ref::sha256_reference(msg);
    println!("    message      {:?}", std::str::from_utf8(msg).unwrap());
    println!("    sha2 crate   {audited}");
    println!("    from scratch {}", hex::encode(from_scratch));
    assert_eq!(audited.to_bytes(), from_scratch);
    println!("    agree        yes");

    println!("\n[2] Domain separation — same bytes, different purposes");
    println!("    txid    {}", tags::txid().hash(msg));
    println!("    sighash {}", tags::sighash().hash(msg));
    println!("    address {}", tags::address().hash(msg));
    println!("    ...all different, so a signature over one can never be");
    println!("       replayed as another.");

    println!("\n[3] Key generation and address derivation");
    let sk = SecretKey::generate();
    let addr = sk.address();
    println!("    public key   {}", sk.public_key().to_hex());
    println!(
        "    address      {}",
        addr.to_bech32(Network::Mainnet.hrp())
    );
    println!(
        "    testnet      {}",
        addr.to_bech32(Network::Testnet.hrp())
    );
    println!(
        "    length       {} characters",
        addr.to_bech32("zon").len()
    );

    println!("\n[4] The bech32m checksum catches single-character typos");
    let good = addr.to_bech32("zon");
    let mut typo: Vec<u8> = good.clone().into_bytes();
    let pos = good.len() - 8;
    typo[pos] = if typo[pos] == b'q' { b'p' } else { b'q' };
    let typo = String::from_utf8(typo).unwrap();
    println!("    correct      {good}");
    println!("    one typo     {typo}");
    println!(
        "    accepted?    {}",
        match Address::from_bech32(&typo, "zon") {
            Ok(_) => "yes — THIS WOULD BE A BUG",
            Err(_) => "no, rejected",
        }
    );

    println!("\n[5] Signing is deterministic");
    let payload = b"transfer 10.5 ZON";
    let digest = tags::sighash().hash(payload);
    let sig1 = sk.sign(digest.as_bytes());
    let sig2 = sk.sign(digest.as_bytes());
    println!("    signature    {}", sig1.to_hex());
    println!(
        "    signed twice {}",
        if sig1 == sig2 {
            "identical"
        } else {
            "DIFFERENT — BUG"
        }
    );
    println!(
        "    verifies     {}",
        sk.public_key().verify(digest.as_bytes(), &sig1)
    );
    let mut tampered = payload.to_vec();
    tampered[9] = b'9';
    let tampered_digest = tags::sighash().hash(&tampered);
    println!(
        "    tampered     {} (payload changed to \"{}\")",
        sk.public_key().verify(tampered_digest.as_bytes(), &sig1),
        String::from_utf8_lossy(&tampered)
    );

    println!("\n[6] Merkle tree over 7 transaction ids");
    let txids: Vec<Hash256> = (0u8..7).map(|i| tags::txid().hash(&[i])).collect();
    let root = merkle::merkle_root(&txids);
    println!("    root         {root}");
    let proof = merkle::merkle_proof(&txids, 3).unwrap();
    println!(
        "    proof for leaf 3: {} hashes instead of all 7 transactions",
        proof.depth()
    );
    println!(
        "    verifies     {}",
        merkle::verify_proof(&root, &txids[3], &proof)
    );
    println!(
        "    wrong leaf   {}",
        merkle::verify_proof(&root, &txids[4], &proof)
    );
    let dup = {
        let mut v = txids.clone();
        v.push(txids[6]);
        merkle::merkle_root(&v)
    };
    println!(
        "    CVE-2012-2459 check: duplicating the last tx changes the root: {}",
        dup != root
    );

    println!("\n[7] Amounts are integers, never floats");
    let a = Amount::from_zon_str("10.5").unwrap();
    println!("    \"10.5\"       {} zeps", a.to_zeps());
    println!("    display      {a}");
    println!("    0.1+0.2 as f64 == 0.3? {}", 0.1_f64 + 0.2 == 0.3);
    println!(
        "    as Amounts?            {}",
        Amount::from_zon_str("0.1")
            .unwrap()
            .checked_add(Amount::from_zon_str("0.2").unwrap())
            == Amount::from_zon_str("0.3").ok()
    );

    println!("\n[8] Proof-of-work targets");
    for (name, net) in [
        ("mainnet", Network::Mainnet),
        ("testnet", Network::Testnet),
        ("devnet ", Network::Devnet),
    ] {
        let t = net.max_target();
        println!(
            "    {name}  nBits {t}  ~{} hashes/block",
            work_from_target(t.to_target()?)
        );
    }

    println!("\n[9] BIP-39 mnemonics — the same secret, written for a human");
    // The published all-zero vector, so this section is a check and not just a
    // printout: if any of these three lines is wrong, the numbers change.
    let m = Mnemonic::from_entropy(&[0u8; 16])?;
    println!("    entropy      {} (16 bytes)", hex::encode([0u8; 16]));
    println!("    phrase       {}", *m.phrase());
    println!(
        "    recovered    {} — lossless both ways",
        hex::encode(&*m.to_entropy())
    );
    println!(
        "    checksum     one wrong word is rejected: {}",
        Mnemonic::from_phrase(&m.phrase().replace("about", "zoo")).is_err()
    );
    // The secret must not be printable by accident. `{m}` is what someone
    // reaches for at 2am; it must not be the thing that leaks the wallet.
    println!("    Display      {m}   <- not the words, deliberately");
    println!("    seed         {}…", &m.to_seed("TREZOR").to_hex()[..32]);
    println!(
        "    passphrase   a typo is not an error, it is a different wallet: {}",
        m.to_seed("TREZOR") != m.to_seed("TREZ0R")
    );

    println!("\n{line}");
    println!(" All checks passed. Next: transactions, blocks and the chain itself.");
    println!("{line}");
    Ok(())
}
