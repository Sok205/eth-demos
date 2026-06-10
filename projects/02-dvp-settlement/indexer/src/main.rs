//! Usage: cargo run -- <TOKEN_A> <TOKEN_B> [SETTLEMENT] [--to-block N]
//! Reads RPC_URL (default http://127.0.0.1:8545).
//!
//! Replays Transfer events for both legs of a settlement and reconciles each
//! token's off-chain balances against on-chain truth. If a Settlement address
//! is given, also replays its lifecycle events and prints each trade's state.

use std::collections::{HashMap, HashSet};

use alloy::primitives::{Address, U256};
use alloy::providers::{Provider, ProviderBuilder};
use alloy::rpc::types::Filter;
use alloy::sol;
use eyre::{eyre, Result};

use indexer_core::balances::{reconcile, BalanceMap};
use indexer_core::decode::decode_transfer;
use indexer_core::types::BalanceSource;

use dvp_settlement_indexer::lifecycle::{decode_lifecycle, LifecycleEvent, TradeBook};

sol! {
    #[sol(rpc)]
    contract IERC20 {
        function balanceOf(address account) external view returns (uint256);
    }
}

struct LiveBalances(HashMap<Address, U256>);
impl BalanceSource for LiveBalances {
    fn balance_of(&self, who: Address) -> U256 {
        self.0.get(&who).copied().unwrap_or(U256::ZERO)
    }
}

async fn reconcile_token<P: Provider>(
    provider: &P,
    token: Address,
    to_block: Option<u64>,
) -> Result<bool> {
    let mut filter = Filter::new().address(token).from_block(0);
    if let Some(tb) = to_block {
        filter = filter.to_block(tb);
    }
    let logs = provider.get_logs(&filter).await?;

    let mut map = BalanceMap::new();
    let mut seen: HashSet<Address> = HashSet::new();
    for log in &logs {
        if let Some(t) = decode_transfer(log) {
            map.apply(&t);
            if t.from != Address::ZERO {
                seen.insert(t.from);
            }
            if t.to != Address::ZERO {
                seen.insert(t.to);
            }
        }
    }

    let erc20 = IERC20::new(token, provider);
    let mut chain = HashMap::new();
    for &a in &seen {
        chain.insert(a, erc20.balanceOf(a).call().await?);
    }
    let live = LiveBalances(chain);
    let addrs: Vec<Address> = seen.iter().copied().collect();

    println!("token {token}: indexed {} logs", logs.len());
    let drift = reconcile(&map, &live, &addrs);
    if drift.is_empty() {
        println!("  OK: reconciled");
        Ok(true)
    } else {
        for d in &drift {
            println!("  DRIFT {}: replay {} != chain {}", d.who, d.off_chain, d.on_chain);
        }
        Ok(false)
    }
}

async fn print_lifecycle<P: Provider>(
    provider: &P,
    settlement: Address,
    to_block: Option<u64>,
) -> Result<()> {
    let mut filter = Filter::new().address(settlement).from_block(0);
    if let Some(tb) = to_block {
        filter = filter.to_block(tb);
    }
    let logs = provider.get_logs(&filter).await?;

    let mut book = TradeBook::new();
    let mut ids: Vec<U256> = Vec::new();
    for log in &logs {
        if let Some(ev) = decode_lifecycle(log) {
            let id = match &ev {
                LifecycleEvent::Proposed { id, .. } => *id,
                LifecycleEvent::Settled { id } => *id,
                LifecycleEvent::Cancelled { id } => *id,
            };
            if !ids.contains(&id) {
                ids.push(id);
            }
            book.apply(&ev);
        }
    }
    ids.sort_unstable();

    println!("\nsettlement {settlement}: {} lifecycle event(s)", logs.len());
    for id in &ids {
        println!("  trade #{id}: {:?}", book.get(*id));
    }
    Ok(())
}

#[tokio::main]
async fn main() -> Result<()> {
    let rpc = std::env::var("RPC_URL").unwrap_or_else(|_| "http://127.0.0.1:8545".to_string());
    let args: Vec<String> = std::env::args().collect();

    let token_a: Address = args
        .get(1)
        .ok_or_else(|| eyre!("usage: indexer <token-a> <token-b> [--to-block N]"))?
        .parse()?;
    let token_b: Address = args
        .get(2)
        .ok_or_else(|| eyre!("usage: indexer <token-a> <token-b> [--to-block N]"))?
        .parse()?;
    // Optional third positional: the Settlement contract address.
    let settlement: Option<Address> = args
        .get(3)
        .filter(|s| !s.starts_with("--"))
        .map(|s| s.parse())
        .transpose()?;
    let to_block: Option<u64> = args
        .iter()
        .position(|a| a == "--to-block")
        .and_then(|i| args.get(i + 1))
        .map(|n| n.parse())
        .transpose()?;

    let provider = ProviderBuilder::new().connect_http(rpc.parse()?);

    let a_ok = reconcile_token(&provider, token_a, to_block).await?;
    let b_ok = reconcile_token(&provider, token_b, to_block).await?;

    if a_ok && b_ok {
        println!("\nOK: both legs reconciled");
    } else {
        println!("\nDRIFT detected on at least one leg");
    }

    if let Some(settlement) = settlement {
        print_lifecycle(&provider, settlement, to_block).await?;
    }
    Ok(())
}
