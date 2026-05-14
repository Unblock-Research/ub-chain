use tracing::info;
use ub_types::Block;
use crate::ValidatorSet;

#[derive(Debug, Clone, PartialEq)]
pub enum Step {
    Propose,
    PreVote,
    PreCommit,
    Commit,
}

pub struct ConsensusEngine {
    pub height: u64,
    pub round: u32,
    pub step: Step,
    pub validators: ValidatorSet,
    committed_blocks: Vec<Block>,
}

impl ConsensusEngine {
    pub fn new(validators: ValidatorSet) -> Self {
        info!("Consensus engine initialized with {} validators", validators.len());
        Self {
            height: 0,
            round: 0,
            step: Step::Propose,
            validators,
            committed_blocks: Vec::new(),
        }
    }

    pub fn start_round(&mut self) {
        self.step = Step::Propose;
        let leader = self.validators.leader_for_round(self.round);
        info!(height = self.height, round = self.round, leader = %leader.address, "Starting round");
    }

    pub fn on_proposal(&mut self, block: &Block) {
        info!(height = block.header.height, "Received proposal");
        self.step = Step::PreVote;
    }

    pub fn on_prevote(&mut self, _block_hash: &[u8; 32], _voter: &ub_types::AccountAddress) {
        info!(round = self.round, "Received prevote");
        // In full impl: collect votes, check quorum
        self.step = Step::PreCommit;
    }

    pub fn on_precommit(&mut self, block: Block) {
        info!(height = block.header.height, "Block committed");
        self.committed_blocks.push(block);
        self.height += 1;
        self.round = 0;
        self.step = Step::Commit;
    }

    pub fn latest_height(&self) -> u64 {
        self.height
    }
}
