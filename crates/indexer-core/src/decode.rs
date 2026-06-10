use alloy::primitives::{keccak256, Address, U256};
use alloy::rpc::types::Log;

use crate::types::Transfer;

pub fn decode_transfer(log: &Log) -> Option<Transfer> {
    let topics = log.topics();
    let sig = keccak256("Transfer(address,address,uint256)");
    if topics.len() != 3 || topics[0] != sig {
        return None;
    }

    Some(Transfer {
        from: Address::from_word(topics[1]),
        to: Address::from_word(topics[2]),
        value: U256::from_be_slice(&log.inner.data.data),
    })
}
