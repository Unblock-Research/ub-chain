use axum::{Json, Extension};
use serde::Serialize;
use crate::state::SharedChainState;

#[derive(Serialize)]
pub struct ChainIdResponse { pub chain_id: u64 }

#[derive(Serialize)]
pub struct BlockHeightResponse { pub height: u64 }

#[derive(Serialize)]
pub struct ChainStatusResponse {
    pub chain_id: u64,
    pub height: u64,
    pub difficulty: u32,
    pub target: String,
    pub total_blocks_mined: usize,
    pub total_rewards: u64,
}

#[derive(Serialize)]
pub struct DifficultyResponse {
    pub difficulty: u32,
    pub target: String,
}

pub async fn chain_id(Extension(state): Extension<SharedChainState>) -> Json<ChainIdResponse> {
    let s = state.read().await;
    Json(ChainIdResponse { chain_id: s.chain_id })
}

pub async fn latest_height(Extension(state): Extension<SharedChainState>) -> Json<BlockHeightResponse> {
    let s = state.read().await;
    Json(BlockHeightResponse { height: s.height })
}

pub async fn chain_status(Extension(state): Extension<SharedChainState>) -> Json<ChainStatusResponse> {
    let s = state.read().await;
    Json(ChainStatusResponse {
        chain_id: s.chain_id,
        height: s.height,
        difficulty: s.difficulty,
        target: s.target.clone(),
        total_blocks_mined: s.blocks.len(),
        total_rewards: s.total_rewards,
    })
}

pub async fn get_difficulty(Extension(state): Extension<SharedChainState>) -> Json<DifficultyResponse> {
    let s = state.read().await;
    Json(DifficultyResponse {
        difficulty: s.difficulty,
        target: s.target.clone(),
    })
}

pub async fn recent_blocks(Extension(state): Extension<SharedChainState>) -> Json<serde_json::Value> {
    let s = state.read().await;
    let recent: Vec<_> = s.blocks.iter().rev().take(20).cloned().collect();
    Json(serde_json::json!({ "blocks": recent }))
}
