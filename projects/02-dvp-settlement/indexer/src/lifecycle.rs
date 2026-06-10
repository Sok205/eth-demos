use std::collections::HashMap;

use alloy::primitives::{keccak256, Address, U256};
use alloy::rpc::types::Log;

// A decoded lifecycle event from the Settlement contract.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum LifecycleEvent {
    Proposed {
        id: U256,
        party_a: Address,
        party_b: Address,
    },
    Settled {
        id: U256,
    },
    Cancelled {
        id: U256,
    },
}

// The off-chain state of a single trade, rebuilt from its events.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum TradeState {
    Proposed,
    Settled,
    Cancelled,
}

// YOUR learning surface.
//
// Match a raw log against the three Settlement events and decode it.
pub fn decode_lifecycle(log: &Log) -> Option<LifecycleEvent> {
    let trade_proposed = keccak256("TradeProposed(uint256,address,address)");
    let trade_settled = keccak256("TradeSettled(uint256)");
    let trade_cancelled = keccak256("TradeCancelled(uint256)");

    match log.topics()[0] {
        t if t == trade_proposed => Some(LifecycleEvent::Proposed {
            id: U256::from_be_slice(log.topics()[1].as_slice()),
            party_a: Address::from_word(log.topics()[2]),
            party_b: Address::from_word(log.topics()[3]),
        }),
        t if t == trade_settled => Some(LifecycleEvent::Settled {
            id: U256::from_be_slice(log.topics()[1].as_slice()),
        }),
        t if t == trade_cancelled => Some(LifecycleEvent::Cancelled {
            id: U256::from_be_slice(log.topics()[1].as_slice()),
        }),
        _ => None,
    }
}

// Folds a stream of lifecycle events into per-trade state.
#[derive(Debug, Default)]
pub struct TradeBook {
    inner: HashMap<U256, TradeState>,
}

impl TradeBook {
    pub fn new() -> Self {
        Self::default()
    }

    pub fn get(&self, id: U256) -> Option<TradeState> {
        self.inner.get(&id).copied()
    }

    // YOUR learning surface.
    //
    // Fold one event into the book: a Proposed records State::Proposed for that
    // id; a Settled / Cancelled overwrites that id's state.
    pub fn apply(&mut self, ev: &LifecycleEvent) {
        // _TODO: match on ev; write the right TradeState into `inner` for its id.

        match ev {
            LifecycleEvent::Proposed {
                id,
                party_a,
                party_b,
            } => {
                self.inner.insert(*id, TradeState::Proposed);
            }
            LifecycleEvent::Settled { id } => {
                self.inner.insert(*id, TradeState::Settled);
            }
            LifecycleEvent::Cancelled { id } => {
                self.inner.insert(*id, TradeState::Cancelled);
            }
        }

        let _ = ev;
    }
}
