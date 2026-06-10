use std::collections::HashMap;

use alloy::primitives::{Address, U256};

use crate::types::{BalanceSource, Drift, Transfer};

#[derive(Debug, Default)]
pub struct BalanceMap {
    inner: HashMap<Address, U256>,
}

impl BalanceMap {
    pub fn new() -> Self {
        Self::default()
    }

    pub fn get(&self, who: Address) -> U256 {
        self.inner.get(&who).copied().unwrap_or(U256::ZERO)
    }

    pub fn apply(&mut self, t: &Transfer) {
        if t.from != Address::ZERO {
            *self.inner.entry(t.from).or_insert(U256::ZERO) -= t.value;
        }
        if t.to != Address::ZERO {
            *self.inner.entry(t.to).or_insert(U256::ZERO) += t.value;
        }
    }
}

pub fn reconcile(map: &BalanceMap, chain: &dyn BalanceSource, addrs: &[Address]) -> Vec<Drift> {
    let mut drifts = Vec::new();
    for addr in addrs {
        let on_chain = chain.balance_of(*addr);
        let off_chain = map.get(*addr);
        if on_chain != off_chain {
            drifts.push(Drift { who: *addr, on_chain, off_chain });
        }
    }
    drifts
}
