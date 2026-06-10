use alloy::primitives::{keccak256, Address, Bytes, LogData, B256, U256};
use alloy::rpc::types::Log;

use dvp_settlement_indexer::lifecycle::{decode_lifecycle, LifecycleEvent, TradeBook, TradeState};

fn addr(b: u8) -> Address {
    Address::with_last_byte(b)
}

// An indexed uint256 occupies a full 32-byte topic word.
fn id_word(id: u64) -> B256 {
    B256::from(U256::from(id).to_be_bytes::<32>())
}

fn log_from(topics: Vec<B256>) -> Log {
    let inner = alloy::primitives::Log {
        address: Address::ZERO,
        data: LogData::new(topics, Bytes::new()).expect("valid log data"),
    };
    Log { inner, ..Default::default() }
}

fn proposed_log(id: u64, a: Address, b: Address) -> Log {
    let sig = keccak256("TradeProposed(uint256,address,address)");
    log_from(vec![sig, id_word(id), a.into_word(), b.into_word()])
}

fn settled_log(id: u64) -> Log {
    let sig = keccak256("TradeSettled(uint256)");
    log_from(vec![sig, id_word(id)])
}

fn cancelled_log(id: u64) -> Log {
    let sig = keccak256("TradeCancelled(uint256)");
    log_from(vec![sig, id_word(id)])
}

#[test]
fn decode_proposed() {
    let log = proposed_log(7, addr(1), addr(2));
    let ev = decode_lifecycle(&log).expect("should decode a TradeProposed");
    assert_eq!(
        ev,
        LifecycleEvent::Proposed { id: U256::from(7), party_a: addr(1), party_b: addr(2) }
    );
}

#[test]
fn decode_settled() {
    let log = settled_log(7);
    assert_eq!(decode_lifecycle(&log), Some(LifecycleEvent::Settled { id: U256::from(7) }));
}

#[test]
fn decode_cancelled() {
    let log = cancelled_log(3);
    assert_eq!(decode_lifecycle(&log), Some(LifecycleEvent::Cancelled { id: U256::from(3) }));
}

#[test]
fn decode_rejects_unrelated_log() {
    // A Transfer log is not a lifecycle event.
    let sig = keccak256("Transfer(address,address,uint256)");
    let log = log_from(vec![sig, id_word(1), id_word(2)]);
    assert!(decode_lifecycle(&log).is_none());
}

#[test]
fn book_folds_proposed_then_settled() {
    let mut book = TradeBook::new();
    book.apply(&LifecycleEvent::Proposed { id: U256::from(1), party_a: addr(1), party_b: addr(2) });
    assert_eq!(book.get(U256::from(1)), Some(TradeState::Proposed));

    book.apply(&LifecycleEvent::Settled { id: U256::from(1) });
    assert_eq!(book.get(U256::from(1)), Some(TradeState::Settled));
}

#[test]
fn book_folds_cancelled() {
    let mut book = TradeBook::new();
    book.apply(&LifecycleEvent::Proposed { id: U256::from(2), party_a: addr(1), party_b: addr(2) });
    book.apply(&LifecycleEvent::Cancelled { id: U256::from(2) });
    assert_eq!(book.get(U256::from(2)), Some(TradeState::Cancelled));
}

#[test]
fn book_unknown_trade_is_none() {
    let book = TradeBook::new();
    assert_eq!(book.get(U256::from(99)), None);
}
