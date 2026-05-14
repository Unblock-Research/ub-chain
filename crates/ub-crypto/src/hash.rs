use ub_types::{Block, Transaction};

pub fn ub_hash(data: &[u8]) -> [u8; 32] {
    *blake3::hash(data).as_bytes()
}

pub fn hash_block(block: &Block) -> [u8; 32] {
    let bytes = serde_json::to_vec(&block.header).unwrap_or_default();
    ub_hash(&bytes)
}

pub fn hash_transaction(tx: &Transaction) -> [u8; 32] {
    let bytes = serde_json::to_vec(tx).unwrap_or_default();
    ub_hash(&bytes)
}
