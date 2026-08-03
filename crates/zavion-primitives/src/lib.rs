//! # zavion-primitives
//!
//! The vocabulary of the Zavion Network. Every other crate speaks in these
//! types. This crate has **no** cryptography, **no** I/O, **no** async, and no
//! dependencies beyond `hex`, `serde` and `thiserror` — it is pure data.
//!
//! That constraint is deliberate. These types appear in consensus rules, in the
//! wallet, in the RPC layer, and eventually in a WASM light client compiled for
//! a browser. Anything heavy here would be paid for everywhere.
//!
//! ## What lives here
//!
//! | Type            | Purpose                                              |
//! |-----------------|------------------------------------------------------|
//! | [`Hash256`]     | 32-byte digest — block ids, txids, merkle roots       |
//! | [`U256`]        | 256-bit integer — PoW target comparison, chain work   |
//! | [`CompactTarget`]| 32-bit packed difficulty target (`nBits`)            |
//! | [`Amount`]      | ZON quantity in zeps, checked arithmetic only         |
//! | [`Address`]     | account identifier, bech32m-encoded                   |
//! | [`bech32m`]     | the address string codec, written from scratch        |
//!
//! ## Naming and units
//!
//! ```text
//!   Network : Zavion Network
//!   Coin    : Zavion
//!   Ticker  : ZON
//!   Base unit: zep      1 ZON = 100_000_000 zep
//!   Supply cap: 100_000_000 ZON
//!   Address : zon1…  (mainnet)  tzon1…  (testnet)  rzon1…  (devnet)
//! ```
//!
//! ## Invariants this crate upholds
//!
//! 1. No arithmetic on [`Amount`] or [`U256`] can silently wrap. Every operation
//!    is `checked_*`, `saturating_*` or `overflowing_*` and says so in its name.
//! 2. No constructor accepts a wrong-sized slice without erroring.
//! 3. Every string encoding is canonical: exactly one string per value, and
//!    decoding rejects every non-canonical spelling.
//! 4. Nothing here panics on untrusted input. A panic reachable from a network
//!    message is a remote denial of service.

// No `unsafe` anywhere in the consensus vocabulary. If a value type needs
// unsafe to be fast, the design is wrong.
#![forbid(unsafe_code)]
#![warn(missing_debug_implementations)]

pub mod address;
pub mod amount;
pub mod bech32m;
pub mod error;
pub mod hash;
pub mod target;
pub mod uint;

pub use address::{Address, HRP_DEVNET, HRP_MAINNET, HRP_TESTNET};
pub use amount::{Amount, DECIMALS, TOTAL_SUPPLY_CAP, ZEPS_PER_ZON};
pub use error::{Error, Result};
pub use hash::Hash256;
pub use target::{
    work_from_target, CompactTarget, MAX_TARGET_DEVNET, MAX_TARGET_MAINNET, MAX_TARGET_TESTNET,
};
pub use uint::U256;

/// Which Zavion chain a piece of data belongs to.
///
/// # Why a chain id exists at all
///
/// Without one, a transaction signed for the testnet is *byte-identical* to one
/// valid on mainnet. An attacker replays your testnet transaction on mainnet and
/// takes real money. Ethereum learned this the hard way: the 2016 DAO hard fork
/// produced two chains with identical transaction formats, and replay attacks
/// drained accounts on both until EIP-155 introduced a chain id into the signed
/// payload. Zavion binds the chain id into the signature hash from day one.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, serde::Serialize, serde::Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum Network {
    Mainnet,
    Testnet,
    Devnet,
}

impl Network {
    /// The value mixed into every signature hash. Must be unique per network
    /// and must never change for a live chain.
    pub const fn chain_id(self) -> u64 {
        match self {
            Network::Mainnet => 7717,
            Network::Testnet => 7718,
            Network::Devnet => 7719,
        }
    }

    /// Address human-readable prefix for this network.
    pub const fn hrp(self) -> &'static str {
        match self {
            Network::Mainnet => HRP_MAINNET,
            Network::Testnet => HRP_TESTNET,
            Network::Devnet => HRP_DEVNET,
        }
    }

    /// The easiest proof-of-work target this network will ever allow.
    pub const fn max_target(self) -> CompactTarget {
        match self {
            Network::Mainnet => MAX_TARGET_MAINNET,
            Network::Testnet => MAX_TARGET_TESTNET,
            Network::Devnet => MAX_TARGET_DEVNET,
        }
    }

    /// Default P2P listen port.
    pub const fn default_p2p_port(self) -> u16 {
        match self {
            Network::Mainnet => 7717,
            Network::Testnet => 17717,
            Network::Devnet => 27717,
        }
    }

    /// Default JSON-RPC listen port.
    pub const fn default_rpc_port(self) -> u16 {
        match self {
            Network::Mainnet => 7718,
            Network::Testnet => 17718,
            Network::Devnet => 27718,
        }
    }
}

impl core::fmt::Display for Network {
    fn fmt(&self, f: &mut core::fmt::Formatter<'_>) -> core::fmt::Result {
        f.write_str(match self {
            Network::Mainnet => "mainnet",
            Network::Testnet => "testnet",
            Network::Devnet => "devnet",
        })
    }
}

impl core::str::FromStr for Network {
    type Err = Error;
    fn from_str(s: &str) -> Result<Self> {
        match s.to_ascii_lowercase().as_str() {
            "mainnet" | "main" => Ok(Network::Mainnet),
            "testnet" | "test" => Ok(Network::Testnet),
            "devnet" | "dev" | "regtest" => Ok(Network::Devnet),
            other => Err(Error::InvalidAmount(format!("unknown network `{other}`"))),
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn networks_have_distinct_identities() {
        let nets = [Network::Mainnet, Network::Testnet, Network::Devnet];
        // Chain ids must be unique or replay protection is broken.
        for (i, a) in nets.iter().enumerate() {
            for b in nets.iter().skip(i + 1) {
                assert_ne!(a.chain_id(), b.chain_id());
                assert_ne!(a.hrp(), b.hrp());
                assert_ne!(a.default_p2p_port(), b.default_p2p_port());
                assert_ne!(a.default_rpc_port(), b.default_rpc_port());
            }
        }
    }

    #[test]
    fn p2p_and_rpc_ports_never_collide() {
        for n in [Network::Mainnet, Network::Testnet, Network::Devnet] {
            assert_ne!(n.default_p2p_port(), n.default_rpc_port(), "{n}");
        }
    }

    #[test]
    fn network_string_roundtrip() {
        for n in [Network::Mainnet, Network::Testnet, Network::Devnet] {
            assert_eq!(n.to_string().parse::<Network>().unwrap(), n);
        }
        assert!("bitcoin".parse::<Network>().is_err());
    }

    #[test]
    fn address_prefix_matches_network() {
        let a = Address::from_pubkey_hash([1u8; 32]);
        for n in [Network::Mainnet, Network::Testnet, Network::Devnet] {
            let s = a.to_bech32(n.hrp());
            assert!(s.starts_with(n.hrp()), "{n}: {s}");
            assert_eq!(Address::from_bech32(&s, n.hrp()).unwrap(), a);
        }
    }

    #[test]
    fn difficulty_floor_orders_by_network() {
        // devnet easiest, mainnet hardest
        let dev = Network::Devnet.max_target().to_target().unwrap();
        let test = Network::Testnet.max_target().to_target().unwrap();
        let main = Network::Mainnet.max_target().to_target().unwrap();
        assert!(dev > test && test > main);
    }
}
