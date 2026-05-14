use axum::{Json, Extension};
use serde::{Deserialize, Serialize};
use crate::depin_state::{SharedDepinState, RegisteredNode, OnChainCommit};

#[derive(Deserialize)]
pub struct RegisterNodeReq {
    pub node_id: String,
    pub owner: String,
    pub node_type: String,
    pub gpu_model: Option<String>,
    pub gpu_vram_gb: Option<u32>,
    pub cpu_cores: u32,
    pub ram_gb: u32,
    pub storage_gb: u64,
}

#[derive(Deserialize)]
pub struct HeartbeatReq { pub node_id: String }

#[derive(Deserialize)]
pub struct SubmitTaskReq {
    pub requester: String,
    pub task_type: String,
    pub input_data: String,
    pub budget_ubr: u64,
}

#[derive(Deserialize)]
pub struct CompleteTaskReq {
    pub task_id: String,
    pub node_id: String,
    pub result: String,
}

#[derive(Deserialize)]
pub struct StorageDealReq {
    pub requester: String,
    pub data_cid: String,
    pub size_bytes: u64,
    pub duration_hours: u64,
    pub budget_ubr: u64,
}

pub async fn register_node(
    Extension(state): Extension<SharedDepinState>,
    Json(req): Json<RegisterNodeReq>,
) -> Json<serde_json::Value> {
    let mut s = state.write().await;
    let node = RegisteredNode {
        node_id: req.node_id.clone(),
        owner: req.owner,
        node_type: req.node_type,
        gpu_model: req.gpu_model,
        gpu_vram_gb: req.gpu_vram_gb,
        cpu_cores: req.cpu_cores,
        ram_gb: req.ram_gb,
        storage_gb: req.storage_gb,
        status: "online".into(),
        total_tasks_completed: 0,
        total_storage_served_gb: 0,
        total_earned_ubr: 0,
        registered_at: std::time::SystemTime::now().duration_since(std::time::UNIX_EPOCH).unwrap().as_secs(),
        last_heartbeat: std::time::SystemTime::now().duration_since(std::time::UNIX_EPOCH).unwrap().as_secs(),
    };
    let id = s.register_node(node);
    tracing::info!(node_id = %id, "Node registered on chain");
    Json(serde_json::json!({ "node_id": id, "status": "registered" }))
}

pub async fn heartbeat(
    Extension(state): Extension<SharedDepinState>,
    Json(req): Json<HeartbeatReq>,
) -> Json<serde_json::Value> {
    let mut s = state.write().await;
    let ok = s.heartbeat(&req.node_id);
    Json(serde_json::json!({ "ok": ok }))
}

pub async fn submit_task(
    Extension(state): Extension<SharedDepinState>,
    Json(req): Json<SubmitTaskReq>,
) -> Json<serde_json::Value> {
    let mut s = state.write().await;
    let task = s.submit_compute_task(&req.requester, &req.task_type, &req.input_data, req.budget_ubr);
    tracing::info!(task_id = %task.task_id, task_type = %task.task_type, "Compute task created");
    Json(serde_json::to_value(&task).unwrap())
}

pub async fn complete_task(
    Extension(state): Extension<SharedDepinState>,
    Json(req): Json<CompleteTaskReq>,
) -> Json<serde_json::Value> {
    let mut s = state.write().await;
    let ok = s.complete_task(&req.task_id, &req.node_id, &req.result);
    tracing::info!(task_id = %req.task_id, ok, "Task completion");
    Json(serde_json::json!({ "completed": ok }))
}

pub async fn create_storage_deal(
    Extension(state): Extension<SharedDepinState>,
    Json(req): Json<StorageDealReq>,
) -> Json<serde_json::Value> {
    let mut s = state.write().await;
    let deal = s.create_storage_deal(&req.requester, &req.data_cid, req.size_bytes, req.duration_hours, req.budget_ubr);
    tracing::info!(deal_id = %deal.deal_id, "Storage deal created");
    Json(serde_json::to_value(&deal).unwrap())
}

pub async fn list_nodes(Extension(state): Extension<SharedDepinState>) -> Json<serde_json::Value> {
    let s = state.read().await;
    let nodes: Vec<_> = s.nodes.values().cloned().collect();
    Json(serde_json::json!({ "nodes": nodes, "total": nodes.len() }))
}

pub async fn list_tasks(Extension(state): Extension<SharedDepinState>) -> Json<serde_json::Value> {
    let s = state.read().await;
    Json(serde_json::json!({ "tasks": s.compute_tasks, "total": s.compute_tasks.len() }))
}

pub async fn list_deals(Extension(state): Extension<SharedDepinState>) -> Json<serde_json::Value> {
    let s = state.read().await;
    Json(serde_json::json!({ "deals": s.storage_deals, "total": s.storage_deals.len() }))
}

pub async fn leaderboard(Extension(state): Extension<SharedDepinState>) -> Json<serde_json::Value> {
    let s = state.read().await;
    let leaders: Vec<_> = s.leaderboard().into_iter().cloned().collect();
    Json(serde_json::json!({ "leaderboard": leaders }))
}

pub async fn contributions(Extension(state): Extension<SharedDepinState>) -> Json<serde_json::Value> {
    let s = state.read().await;
    let recent: Vec<_> = s.contributions.iter().rev().take(50).cloned().collect();
    Json(serde_json::json!({ "contributions": recent, "total": s.contributions.len() }))
}

pub async fn network_stats(Extension(state): Extension<SharedDepinState>) -> Json<serde_json::Value> {
    let s = state.read().await;
    let total_compute = s.nodes.values().filter(|n| n.node_type == "compute" || n.node_type == "hybrid").count();
    let total_storage = s.nodes.values().filter(|n| n.node_type == "storage" || n.node_type == "hybrid").count();
    let total_gpu_vram: u32 = s.nodes.values().filter_map(|n| n.gpu_vram_gb).sum();
    let total_storage_gb: u64 = s.nodes.values().map(|n| n.storage_gb).sum();
    let total_earned: u64 = s.nodes.values().map(|n| n.total_earned_ubr).sum();
    let online = s.nodes.values().filter(|n| n.status == "online").count();

    Json(serde_json::json!({
        "total_nodes": s.nodes.len(),
        "online_nodes": online,
        "compute_nodes": total_compute,
        "storage_nodes": total_storage,
        "total_gpu_vram_gb": total_gpu_vram,
        "total_storage_gb": total_storage_gb,
        "total_tasks": s.compute_tasks.len(),
        "total_deals": s.storage_deals.len(),
        "total_ubr_distributed": total_earned,
    }))
}

// ===== API Key Management =====

#[derive(Deserialize)]
pub struct GenerateKeyReq {
    pub did: String,
    pub owner: String,
    pub label: String,
}

#[derive(Deserialize)]
pub struct ValidateKeyReq {
    pub api_key: String,
}

#[derive(Deserialize)]
pub struct RevokeKeyReq {
    pub api_key: String,
}

#[derive(Deserialize)]
pub struct ListKeysReq {
    pub did: String,
}

pub async fn generate_api_key(
    Extension(state): Extension<SharedDepinState>,
    Json(req): Json<GenerateKeyReq>,
) -> Json<serde_json::Value> {
    let mut s = state.write().await;
    let key = s.generate_api_key(&req.did, &req.owner, &req.label);
    tracing::info!(did = %req.did, label = %req.label, "API key generated");
    Json(serde_json::to_value(&key).unwrap())
}

pub async fn validate_api_key(
    Extension(state): Extension<SharedDepinState>,
    Json(req): Json<ValidateKeyReq>,
) -> Json<serde_json::Value> {
    let mut s = state.write().await;
    match s.validate_api_key(&req.api_key) {
        Some(key) => Json(serde_json::json!({ "valid": true, "did": key.did, "owner": key.owner })),
        None => Json(serde_json::json!({ "valid": false })),
    }
}

pub async fn revoke_api_key(
    Extension(state): Extension<SharedDepinState>,
    Json(req): Json<RevokeKeyReq>,
) -> Json<serde_json::Value> {
    let mut s = state.write().await;
    let ok = s.revoke_api_key(&req.api_key);
    Json(serde_json::json!({ "revoked": ok }))
}

pub async fn list_api_keys(
    Extension(state): Extension<SharedDepinState>,
    Json(req): Json<ListKeysReq>,
) -> Json<serde_json::Value> {
    let s = state.read().await;
    let keys: Vec<_> = s.list_api_keys(&req.did).into_iter().cloned().collect();
    Json(serde_json::json!({ "keys": keys }))
}

// ===== Authenticated node registration (via API key) =====

#[derive(Deserialize)]
pub struct AuthRegisterNodeReq {
    pub api_key: String,
    pub node_id: String,
    pub node_type: String,
    pub gpu_model: Option<String>,
    pub gpu_vram_gb: Option<u32>,
    pub cpu_cores: u32,
    pub ram_gb: u32,
    pub storage_gb: u64,
}

pub async fn auth_register_node(
    Extension(state): Extension<SharedDepinState>,
    Json(req): Json<AuthRegisterNodeReq>,
) -> Json<serde_json::Value> {
    let mut s = state.write().await;

    // Validate API key first
    let (did, owner) = {
        match s.validate_api_key(&req.api_key) {
            Some(key) => (key.did.clone(), key.owner.clone()),
            None => return Json(serde_json::json!({ "error": "Invalid or expired API key" })),
        }
    };

    let node = RegisteredNode {
        node_id: req.node_id.clone(),
        owner,
        node_type: req.node_type,
        gpu_model: req.gpu_model,
        gpu_vram_gb: req.gpu_vram_gb,
        cpu_cores: req.cpu_cores,
        ram_gb: req.ram_gb,
        storage_gb: req.storage_gb,
        status: "online".into(),
        total_tasks_completed: 0,
        total_storage_served_gb: 0,
        total_earned_ubr: 0,
        registered_at: std::time::SystemTime::now().duration_since(std::time::UNIX_EPOCH).unwrap().as_secs(),
        last_heartbeat: std::time::SystemTime::now().duration_since(std::time::UNIX_EPOCH).unwrap().as_secs(),
    };
    let id = s.register_node(node);
    tracing::info!(node_id = %id, did = %did, "External node registered via API key");
    Json(serde_json::json!({ "node_id": id, "did": did, "status": "registered" }))
}

// ===== Infrastructure Stats =====

pub async fn compute_stats(Extension(state): Extension<SharedDepinState>) -> Json<serde_json::Value> {
    let s = state.read().await;
    let compute_nodes: Vec<_> = s.nodes.values()
        .filter(|n| n.node_type == "compute" || n.node_type == "hybrid")
        .cloned().collect();
    let total_tasks: u64 = compute_nodes.iter().map(|n| n.total_tasks_completed).sum();
    let total_cpu: u32 = compute_nodes.iter().map(|n| n.cpu_cores).sum();
    let total_gpu: u32 = compute_nodes.iter().filter_map(|n| n.gpu_vram_gb).sum();
    let active_jobs = s.compute_tasks.iter().filter(|t| t.status == "running" || t.status == "assigned").count();
    Json(serde_json::json!({
        "compute_nodes": compute_nodes.len(),
        "online": compute_nodes.iter().filter(|n| n.status == "online").count(),
        "total_cpu_cores": total_cpu,
        "total_gpu_vram_gb": total_gpu,
        "total_tasks_completed": total_tasks,
        "active_jobs": active_jobs,
    }))
}

pub async fn storage_stats(Extension(state): Extension<SharedDepinState>) -> Json<serde_json::Value> {
    let s = state.read().await;
    let storage_nodes: Vec<_> = s.nodes.values()
        .filter(|n| n.node_type == "storage" || n.node_type == "hybrid")
        .cloned().collect();
    let total_capacity: u64 = storage_nodes.iter().map(|n| n.storage_gb).sum();
    let total_served: u64 = storage_nodes.iter().map(|n| n.total_storage_served_gb).sum();
    let active_deals = s.storage_deals.iter().filter(|d| d.status == "active").count();
    Json(serde_json::json!({
        "storage_nodes": storage_nodes.len(),
        "online": storage_nodes.iter().filter(|n| n.status == "online").count(),
        "total_capacity_gb": total_capacity,
        "total_served_gb": total_served,
        "active_deals": active_deals,
        "total_deals": s.storage_deals.len(),
    }))
}

pub async fn node_health(Extension(state): Extension<SharedDepinState>) -> Json<serde_json::Value> {
    let s = state.read().await;
    let nodes: Vec<serde_json::Value> = s.nodes.values().map(|n| {
        let now = std::time::SystemTime::now().duration_since(std::time::UNIX_EPOCH).unwrap().as_secs();
        let uptime = now.saturating_sub(n.registered_at);
        let healthy = now.saturating_sub(n.last_heartbeat) < 60;
        serde_json::json!({
            "node_id": n.node_id, "type": n.node_type, "status": n.status,
            "cpu_cores": n.cpu_cores, "ram_gb": n.ram_gb,
            "gpu_model": n.gpu_model, "gpu_vram_gb": n.gpu_vram_gb,
            "storage_gb": n.storage_gb,
            "tasks_completed": n.total_tasks_completed,
            "earned_ubr": n.total_earned_ubr,
            "uptime_secs": uptime, "healthy": healthy,
        })
    }).collect();
    Json(serde_json::json!({ "nodes": nodes, "total": nodes.len() }))
}

// ===== Labbook On-Chain Recording =====

#[derive(Deserialize)]
pub struct RecordCommitReq {
    pub notebook_id: String,
    pub commit_hash: String,
    pub ipfs_cid: String,
    pub author_id: String,
    pub parent_hash: String,
    pub message: String,
    pub commit_type: String,
    pub branch: String,
}

pub async fn record_commit(
    Extension(state): Extension<SharedDepinState>,
    Json(req): Json<RecordCommitReq>,
) -> Json<serde_json::Value> {
    let mut s = state.write().await;
    let commit_id = format!("lbc-{}", s.next_commit_id);
    s.next_commit_id += 1;
    let commit = OnChainCommit {
        commit_id: commit_id.clone(),
        notebook_id: req.notebook_id,
        commit_hash: req.commit_hash,
        ipfs_cid: req.ipfs_cid,
        author: req.author_id,
        parent_hash: req.parent_hash,
        message: req.message,
        commit_type: req.commit_type,
        branch: req.branch,
        timestamp: std::time::SystemTime::now().duration_since(std::time::UNIX_EPOCH).unwrap().as_secs(),
    };
    s.labbook_commits.push(commit.clone());
    tracing::info!(commit_id = %commit_id, notebook = %commit.notebook_id, "Labbook commit recorded on-chain");
    Json(serde_json::json!({
        "commit_id": commit_id,
        "ipfs_cid": commit.ipfs_cid,
        "tx_digest": format!("0x{}", commit_id),
    }))
}

pub async fn list_commits(Extension(state): Extension<SharedDepinState>) -> Json<serde_json::Value> {
    let s = state.read().await;
    let recent: Vec<_> = s.labbook_commits.iter().rev().take(50).cloned().collect();
    Json(serde_json::json!({ "commits": recent, "total": s.labbook_commits.len() }))
}
