use serde::{Deserialize, Serialize};
use ub_types::ObjectID;

#[derive(Debug, Clone, Serialize, Deserialize)]
pub enum ExecutionStatus {
    Success,
    Failure(String),
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct TransactionEffects {
    pub created: Vec<ObjectID>,
    pub mutated: Vec<ObjectID>,
    pub deleted: Vec<ObjectID>,
    pub gas_used: u64,
    pub status: ExecutionStatus,
}
