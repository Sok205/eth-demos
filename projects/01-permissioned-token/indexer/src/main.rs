//! Usage: cargo run -- <TOKEN_ADDRESS> [--to-block N]
//! Reads RPC_URL (default http://127.0.0.1:8545).

use std::collections::{HashMap, HashSet};

use alloy::primitives::{Address, U256};
use alloy::providers::{Provider, ProviderBuilder};
use alloy::rpc::types::Filter;
use alloy::sol;
use eyre::{eyre, Result};

use indexer_core::balances::{reconcile, BalanceMap};
use indexer_core::decode::decode_transfer;
use indexer_core::types::BalanceSource;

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

#[tokio::main]
async fn main() -> Result<()> {
    let rpc = std::env::var("RPC_URL").unwrap_or_else(|_| "http://127.0.0.1:8545".to_string());

    let args: Vec<String> = std::env::args().collect();
    let token: Address = args
        .get(1)
        .ok_or_else(|| eyre!("usage: indexer <token-address> [--to-block N]"))?
        .parse()?;
    let to_block: Option<u64> = args
        .iter()
        .position(|a| a == "--to-block")
        .and_then(|i| args.get(i + 1))
        .map(|n| n.parse())
        .transpose()?;

    let provider = ProviderBuilder::new().connect_http(rpc.parse()?);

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

    let erc20 = IERC20::new(token, &provider);
    let mut chain = HashMap::new();
    for &a in &seen {
        let bal = erc20.balanceOf(a).call().await?;
        chain.insert(a, bal);
    }
    let live = LiveBalances(chain);
    let addrs: Vec<Address> = seen.iter().copied().collect();

    println!(
        "indexed {} logs from token {token}{}",
        logs.len(),
        to_block.map(|b| format!(" (capped at block {b})")).unwrap_or_default()
    );
    for &a in &addrs {
        println!(
            "  {a}  off-chain {:>22}  on-chain {:>22}",
            map.get(a),
            live.balance_of(a)
        );
    }

    let drift = reconcile(&map, &live, &addrs);
    if drift.is_empty() {
        println!("\nOK: reconciled — off-chain replay matches on-chain truth");
    } else {
        println!("\nDRIFT detected on {} address(es):", drift.len());
        for d in &drift {
            println!(
                "  {}: replay {} != chain {}  (gap — backfill needed)",
                d.who, d.off_chain, d.on_chain
            );
        }
    }

    Ok(())
}
