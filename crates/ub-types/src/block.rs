use serde::{Deserialize, Serialize};
use crate::{AccountAddress, SignedTransaction};

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct BlockHeader {
    pub version: u8,
    pub chain_id: u64,
    pub height: u64,
    pub timestamp_ms: u64,
    pub previous_hash: [u8; 32],
    pub state_root: [u8; 32],
    pub transactions_root: [u8; 32],
    pub validator: AccountAddress,
    pub signature: Vec<u8>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct BlockBody {
    pub transactions: Vec<SignedTransaction>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Block {
    pub header: BlockHeader,
    pub body: BlockBody,
}

impl Block {
    pub fn hash(&self) -> [u8; 32] {
        let bytes = serde_json::to_vec(&self.header).unwrap_or_default();
        *blake3::hash(&bytes).as_bytes()
    }
}
