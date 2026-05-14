use tracing::info;
use ub_rpc::{RpcServer, create_shared_state, create_depin_state};

pub struct Node {
    rpc_port: u16,
    data_dir: String,
}

impl Node {
    pub fn new(rpc_port: u16, data_dir: &str) -> Self {
        Self { rpc_port, data_dir: data_dir.to_string() }
    }

    pub async fn start(&self) -> anyhow::Result<()> {
        info!("UB Chain node starting...");
        info!(data_dir = %self.data_dir, "State store: RocksDB");

        let genesis = ub_execution::create_genesis_block(1);
        info!(hash = hex::encode(&genesis.hash()[..8]), "Genesis block loaded");

        let keypair = ub_crypto::Keypair::generate();
        info!(pubkey = hex::encode(&keypair.public_key_bytes()[..8]), "Validator keypair generated");

        let chain_state = create_shared_state(1, 4);
        let depin_state = create_depin_state();
        info!(difficulty = 4, "Chain state initialized — PoW difficulty: 4 leading zeros");
        info!("DePIN state initialized — accepting node registrations");

        let rpc = RpcServer::new(self.rpc_port);
        info!(port = self.rpc_port, "Starting JSON-RPC server with DePIN endpoints");
        rpc.start(chain_state, depin_state).await?;

        Ok(())
    }
}
