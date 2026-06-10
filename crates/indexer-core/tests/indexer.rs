use std::collections::HashMap;

use alloy::primitives::{keccak256, Address, Bytes, LogData, U256};
use alloy::rpc::types::Log;
use indexer_core::balances::{reconcile, BalanceMap};
use indexer_core::decode::decode_transfer;
use indexer_core::types::{BalanceSource, Transfer};

fn addr(b: u8) -> Address {
    Address::with_last_byte(b)
}
fn amt(n: u64) -> U256 {
    U256::from(n)
}

struct MockSource(HashMap<Address, U256>);
impl BalanceSource for MockSource {
    fn balance_of(&self, who: Address) -> U256 {
        self.0.get(&who).copied().unwrap_or(U256::ZERO)
    }
}

fn transfer_log(from: Address, to: Address, value: U256) -> Log {
    let sig = keccak256("Transfer(address,address,uint256)");
    let topics = vec![sig, from.into_word(), to.into_word()];
    let data = Bytes::from(value.to_be_bytes::<32>().to_vec());
    let inner = alloy::primitives::Log {
        address: Address::ZERO,
        data: LogData::new(topics, data).expect("valid log data"),
    };
    Log { inner, ..Default::default() }
}

#[test]
fn apply_mint_then_transfer() {
    let (zero, alice, bob) = (Address::ZERO, addr(1), addr(2));
    let mut map = BalanceMap::new();
    map.apply(&Transfer { from: zero, to: alice, value: amt(1000) });
    map.apply(&Transfer { from: alice, to: bob, value: amt(250) });
    assert_eq!(map.get(alice), amt(750));
    assert_eq!(map.get(bob), amt(250));
}

#[test]
fn reconcile_clean_when_in_sync() {
    let (zero, alice, bob) = (Address::ZERO, addr(1), addr(2));
    let mut map = BalanceMap::new();
    map.apply(&Transfer { from: zero, to: alice, value: amt(1000) });
    map.apply(&Transfer { from: alice, to: bob, value: amt(250) });

    let chain = MockSource(HashMap::from([(alice, amt(750)), (bob, amt(250))]));
    let drift = reconcile(&map, &chain, &[alice, bob]);
    assert!(drift.is_empty(), "expected no drift, got {drift:?}");
}

#[test]
fn reconcile_detects_gap() {
    let (zero, alice, bob) = (Address::ZERO, addr(1), addr(2));
    let mut map = BalanceMap::new();
    map.apply(&Transfer { from: zero, to: alice, value: amt(1000) });
    // the alice->bob transfer was dropped (simulated missed block)

    let chain = MockSource(HashMap::from([(alice, amt(750)), (bob, amt(250))]));
    let drift = reconcile(&map, &chain, &[alice, bob]);
    assert_eq!(drift.len(), 2, "both alice and bob should show drift");
}

#[test]
fn decode_a_transfer_log() {
    let (alice, bob) = (addr(1), addr(2));
    let log = transfer_log(alice, bob, amt(500));
    let decoded = decode_transfer(&log).expect("should decode a Transfer");
    assert_eq!(decoded, Transfer { from: alice, to: bob, value: amt(500) });
}

#[test]
fn decode_rejects_non_transfer_log() {
    let other = keccak256("Approval(address,address,uint256)");
    let inner = alloy::primitives::Log {
        address: Address::ZERO,
        data: LogData::new(vec![other], Bytes::new()).expect("valid log data"),
    };
    let log = Log { inner, ..Default::default() };
    assert!(decode_transfer(&log).is_none());
}
