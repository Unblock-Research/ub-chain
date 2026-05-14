use serde::{Deserialize, Serialize};

#[derive(Debug, Serialize, Deserialize)]
pub struct NodeConfig {
    pub chain_id: u64,
    pub data_dir: String,
    pub rpc_port: u16,
    pub validator_key: Option<String>,
}

impl Default for NodeConfig {
    fn default() -> Self {
        Self {
            chain_id: 1,
            data_dir: "data".to_string(),
            rpc_port: 9000,
            validator_key: None,
        }
    }
}
