use ub_types::*;
use std::time::{SystemTime, UNIX_EPOCH};

pub fn create_genesis_block(chain_id: u64) -> Block {
    let now = SystemTime::now().duration_since(UNIX_EPOCH).unwrap().as_millis() as u64;
    let genesis_tx = SignedTransaction {
        transaction: Transaction {
            kind: TransactionKind::Genesis,
            sender: AccountAddress::default(),
            gas_budget: 0,
            gas_price: 0,
        },
        signature: vec![],
    };

    Block {
        header: BlockHeader {
            version: 1,
            chain_id,
            height: 0,
            timestamp_ms: now,
            previous_hash: [0u8; 32],
            state_root: [0u8; 32],
            transactions_root: [0u8; 32],
            validator: AccountAddress::default(),
            signature: vec![],
        },
        body: BlockBody {
            transactions: vec![genesis_tx],
        },
    }
}
