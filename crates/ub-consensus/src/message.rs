use serde::{Deserialize, Serialize};
use ub_types::{AccountAddress, Block};

#[derive(Debug, Clone, Serialize, Deserialize)]
pub enum ConsensusMessage {
    Propose(Box<Block>),
    PreVote {
        block_hash: [u8; 32],
        round: u32,
        voter: AccountAddress,
    },
    PreCommit {
        block_hash: [u8; 32],
        round: u32,
        voter: AccountAddress,
    },
}
