use alloy::primitives::{Address, U256};

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Transfer {
    pub from: Address,
    pub to: Address,
    pub value: U256,
}

pub trait BalanceSource {
    fn balance_of(&self, who: Address) -> U256;
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Drift {
    pub who: Address,
    pub off_chain: U256,
    pub on_chain: U256,
}
