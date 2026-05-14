use std::sync::Arc;
use tokio::sync::RwLock;
use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct MinedBlock {
    pub height: u64,
    pub hash: String,
    pub nonce: u64,
    pub difficulty: u32,
    pub miner: String,
    pub timestamp: u64,
    pub reward: u64, // in UBR smallest units
}

#[derive(Debug)]
pub struct ChainState {
    pub chain_id: u64,
    pub height: u64,
    pub difficulty: u32,
    pub target: String,
    pub blocks: Vec<MinedBlock>,
    pub total_rewards: u64,
}

impl ChainState {
    pub fn new(chain_id: u64, difficulty: u32) -> Self {
        let target = "0".repeat(difficulty as usize);
        Self {
            chain_id,
            height: 0,
            difficulty,
            target,
            blocks: Vec::new(),
            total_rewards: 0,
        }
    }

    pub fn validate_and_accept(&mut self, hash: &str, nonce: u64, miner: &str) -> Option<MinedBlock> {
        // Check PoW: hash must start with `difficulty` zeros
        if !hash.starts_with(&self.target) {
            return None;
        }

        self.height += 1;
        let reward = 10_000_000_000; // 10 UBR (9 decimals)
        self.total_rewards += reward;

        let block = MinedBlock {
            height: self.height,
            hash: hash.to_string(),
            nonce,
            difficulty: self.difficulty,
            miner: miner.to_string(),
            timestamp: std::time::SystemTime::now()
                .duration_since(std::time::UNIX_EPOCH)
                .unwrap()
                .as_secs(),
            reward,
        };

        self.blocks.push(block.clone());
        Some(block)
    }
}

pub type SharedChainState = Arc<RwLock<ChainState>>;

pub fn create_shared_state(chain_id: u64, difficulty: u32) -> SharedChainState {
    Arc::new(RwLock::new(ChainState::new(chain_id, difficulty)))
}
