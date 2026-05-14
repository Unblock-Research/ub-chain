use serde::{Deserialize, Serialize};
use ub_types::AccountAddress;

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ValidatorInfo {
    pub address: AccountAddress,
    pub public_key: [u8; 32],
    pub stake: u64,
}

#[derive(Debug, Clone)]
pub struct ValidatorSet {
    pub validators: Vec<ValidatorInfo>,
}

impl ValidatorSet {
    pub fn new(validators: Vec<ValidatorInfo>) -> Self {
        Self { validators }
    }

    pub fn leader_for_round(&self, round: u32) -> &ValidatorInfo {
        let idx = (round as usize) % self.validators.len();
        &self.validators[idx]
    }

    pub fn len(&self) -> usize {
        self.validators.len()
    }

    pub fn quorum_threshold(&self) -> usize {
        (self.validators.len() * 2 / 3) + 1
    }
}
