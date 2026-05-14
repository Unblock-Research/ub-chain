use tracing::info;
use ub_types::{Transaction, TransactionKind, UbError};
use crate::{TransactionEffects, ExecutionStatus};

pub trait TransactionExecutor {
    fn execute(&self, tx: &Transaction) -> Result<TransactionEffects, UbError>;
}

pub struct SimpleExecutor;

impl SimpleExecutor {
    pub fn new() -> Self { Self }
}

impl TransactionExecutor for SimpleExecutor {
    fn execute(&self, tx: &Transaction) -> Result<TransactionEffects, UbError> {
        match &tx.kind {
            TransactionKind::Genesis => {
                info!("Executing genesis transaction");
                Ok(TransactionEffects {
                    created: vec![],
                    mutated: vec![],
                    deleted: vec![],
                    gas_used: 0,
                    status: ExecutionStatus::Success,
                })
            }
            TransactionKind::ConsensusCommitPrologue { round, timestamp_ms } => {
                info!(round, timestamp_ms, "Consensus commit prologue");
                Ok(TransactionEffects {
                    created: vec![],
                    mutated: vec![],
                    deleted: vec![],
                    gas_used: 0,
                    status: ExecutionStatus::Success,
                })
            }
            TransactionKind::MoveCall { module, function, .. } => {
                info!(module, function, "Move call execution (stub)");
                Ok(TransactionEffects {
                    created: vec![],
                    mutated: vec![],
                    deleted: vec![],
                    gas_used: tx.gas_budget.min(1000),
                    status: ExecutionStatus::Success,
                })
            }
        }
    }
}
