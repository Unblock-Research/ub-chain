use serde::{Deserialize, Serialize};
use crate::{AccountAddress, ObjectID};

#[derive(Debug, Clone, Serialize, Deserialize)]
pub enum TransactionKind {
    MoveCall {
        package: ObjectID,
        module: String,
        function: String,
        type_args: Vec<String>,
        args: Vec<Vec<u8>>,
    },
    Genesis,
    ConsensusCommitPrologue {
        round: u64,
        timestamp_ms: u64,
    },
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Transaction {
    pub kind: TransactionKind,
    pub sender: AccountAddress,
    pub gas_budget: u64,
    pub gas_price: u64,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct SignedTransaction {
    pub transaction: Transaction,
    pub signature: Vec<u8>,
}

impl Transaction {
    pub fn digest(&self) -> [u8; 32] {
        let bytes = serde_json::to_vec(self).unwrap_or_default();
        *blake3::hash(&bytes).as_bytes()
    }
}
