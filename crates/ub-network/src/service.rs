use tokio::sync::mpsc;
use tracing::info;
use ub_types::{Block, SignedTransaction};
use crate::NetworkConfig;

pub struct NetworkService {
    _config: NetworkConfig,
    tx_sender: mpsc::Sender<SignedTransaction>,
    pub tx_receiver: mpsc::Receiver<SignedTransaction>,
    block_sender: mpsc::Sender<Block>,
    pub block_receiver: mpsc::Receiver<Block>,
}

impl NetworkService {
    pub fn new(config: NetworkConfig) -> Self {
        let (tx_sender, tx_receiver) = mpsc::channel(1000);
        let (block_sender, block_receiver) = mpsc::channel(100);
        info!(addr = %config.listen_addr, "Network service created (channel-based MVP)");
        Self { _config: config, tx_sender, tx_receiver, block_sender, block_receiver }
    }

    pub async fn broadcast_transaction(&self, tx: SignedTransaction) -> anyhow::Result<()> {
        self.tx_sender.send(tx).await?;
        Ok(())
    }

    pub async fn broadcast_block(&self, block: Block) -> anyhow::Result<()> {
        self.block_sender.send(block).await?;
        Ok(())
    }
}
