use axum::{Json, Extension};
use serde::{Deserialize, Serialize};
use crate::state::SharedChainState;

#[derive(Deserialize)]
pub struct SendTxRequest { pub tx_bytes: String }

#[derive(Serialize)]
pub struct SendTxResponse { pub digest: String }

#[derive(Deserialize)]
pub struct SubmitBlockRequest {
    pub hash: String,
    pub nonce: u64,
    pub miner: String,
}

#[derive(Serialize)]
pub struct SubmitBlockResponse {
    pub accepted: bool,
    pub height: Option<u64>,
    pub reward: Option<u64>,
    pub message: String,
}

pub async fn send_transaction(Json(req): Json<SendTxRequest>) -> Json<SendTxResponse> {
    let digest = format!("0x{}", hex::encode(blake3::hash(req.tx_bytes.as_bytes()).as_bytes()));
    tracing::info!(digest, "Transaction received");
    Json(SendTxResponse { digest })
}

pub async fn submit_block(
    Extension(state): Extension<SharedChainState>,
    Json(req): Json<SubmitBlockRequest>,
) -> Json<SubmitBlockResponse> {
    let mut s = state.write().await;
    match s.validate_and_accept(&req.hash, req.nonce, &req.miner) {
        Some(block) => {
            tracing::info!(
                height = block.height,
                hash = %block.hash,
                nonce = block.nonce,
                miner = %block.miner,
                "Block accepted"
            );
            Json(SubmitBlockResponse {
                accepted: true,
                height: Some(block.height),
                reward: Some(block.reward),
                message: format!("Block #{} accepted", block.height),
            })
        }
        None => {
            tracing::debug!(hash = %req.hash, "Block rejected — does not meet difficulty target");
            Json(SubmitBlockResponse {
                accepted: false,
                height: None,
                reward: None,
                message: "Hash does not meet difficulty target".into(),
            })
        }
    }
}
