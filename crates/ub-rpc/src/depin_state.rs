use std::collections::HashMap;
use std::sync::Arc;
use tokio::sync::RwLock;
use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct RegisteredNode {
    pub node_id: String,
    pub owner: String,
    pub node_type: String, // "compute", "storage", "hybrid"
    pub gpu_model: Option<String>,
    pub gpu_vram_gb: Option<u32>,
    pub cpu_cores: u32,
    pub ram_gb: u32,
    pub storage_gb: u64,
    pub status: String, // "online", "offline", "busy"
    pub total_tasks_completed: u64,
    pub total_storage_served_gb: u64,
    pub total_earned_ubr: u64,
    pub registered_at: u64,
    pub last_heartbeat: u64,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ComputeTask {
    pub task_id: String,
    pub requester: String,
    pub task_type: String, // "ml_inference", "ml_training", "data_analysis", "render", "compile"
    pub input_data: String, // CID or inline data
    pub budget_ubr: u64,
    pub status: String, // "pending", "assigned", "running", "completed", "failed"
    pub assigned_node: Option<String>,
    pub result: Option<String>,
    pub created_at: u64,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct StorageDeal {
    pub deal_id: String,
    pub requester: String,
    pub data_cid: String,
    pub size_bytes: u64,
    pub duration_hours: u64,
    pub budget_ubr: u64,
    pub status: String, // "active", "expired", "cancelled"
    pub assigned_node: Option<String>,
    pub created_at: u64,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ContributionRecord {
    pub node_id: String,
    pub owner: String,
    pub contribution_type: String, // "compute", "storage"
    pub amount: u64, // tasks completed or GB stored
    pub ubr_earned: u64,
    pub timestamp: u64,
}

#[derive(Debug)]
pub struct DepinState {
    pub nodes: HashMap<String, RegisteredNode>,
    pub compute_tasks: Vec<ComputeTask>,
    pub storage_deals: Vec<StorageDeal>,
    pub contributions: Vec<ContributionRecord>,
    pub next_task_id: u64,
    pub next_deal_id: u64,
    pub labbook_commits: Vec<OnChainCommit>,
    pub next_commit_id: u64,
    pub api_keys: HashMap<String, ApiKey>,
}

impl DepinState {
    pub fn new() -> Self {
        Self {
            nodes: HashMap::new(),
            compute_tasks: Vec::new(),
            storage_deals: Vec::new(),
            contributions: Vec::new(),
            next_task_id: 1,
            next_deal_id: 1,
            api_keys: HashMap::new(),
            labbook_commits: Vec::new(),
            next_commit_id: 1,
        }
    }

    pub fn register_node(&mut self, node: RegisteredNode) -> String {
        let id = node.node_id.clone();
        self.nodes.insert(id.clone(), node);
        id
    }

    pub fn heartbeat(&mut self, node_id: &str) -> bool {
        if let Some(node) = self.nodes.get_mut(node_id) {
            node.last_heartbeat = now();
            node.status = "online".into();
            true
        } else {
            false
        }
    }

    pub fn submit_compute_task(&mut self, requester: &str, task_type: &str, input: &str, budget: u64) -> ComputeTask {
        let task_id = format!("task-{}", self.next_task_id);
        self.next_task_id += 1;

        // Find an available compute/hybrid node
        let assigned = self.nodes.values()
            .find(|n| (n.node_type == "compute" || n.node_type == "hybrid") && n.status == "online")
            .map(|n| n.node_id.clone());

        let task = ComputeTask {
            task_id: task_id.clone(),
            requester: requester.to_string(),
            task_type: task_type.to_string(),
            input_data: input.to_string(),
            budget_ubr: budget,
            status: if assigned.is_some() { "assigned".into() } else { "pending".into() },
            assigned_node: assigned,
            result: None,
            created_at: now(),
        };
        self.compute_tasks.push(task.clone());
        task
    }

    pub fn complete_task(&mut self, task_id: &str, node_id: &str, result: &str) -> bool {
        if let Some(task) = self.compute_tasks.iter_mut().find(|t| t.task_id == task_id) {
            task.status = "completed".into();
            task.result = Some(result.to_string());

            // Reward the node
            if let Some(node) = self.nodes.get_mut(node_id) {
                node.total_tasks_completed += 1;
                node.total_earned_ubr += task.budget_ubr;
                node.status = "online".into();
            }

            self.contributions.push(ContributionRecord {
                node_id: node_id.to_string(),
                owner: self.nodes.get(node_id).map(|n| n.owner.clone()).unwrap_or_default(),
                contribution_type: "compute".into(),
                amount: 1,
                ubr_earned: task.budget_ubr,
                timestamp: now(),
            });
            true
        } else {
            false
        }
    }

    pub fn create_storage_deal(&mut self, requester: &str, cid: &str, size: u64, duration: u64, budget: u64) -> StorageDeal {
        let deal_id = format!("deal-{}", self.next_deal_id);
        self.next_deal_id += 1;

        let assigned = self.nodes.values()
            .find(|n| (n.node_type == "storage" || n.node_type == "hybrid") && n.status == "online" && n.storage_gb > 0)
            .map(|n| n.node_id.clone());

        let deal = StorageDeal {
            deal_id: deal_id.clone(),
            requester: requester.to_string(),
            data_cid: cid.to_string(),
            size_bytes: size,
            duration_hours: duration,
            budget_ubr: budget,
            status: "active".into(),
            assigned_node: assigned.clone(),
            created_at: now(),
        };
        self.storage_deals.push(deal.clone());

        // Track contribution
        if let Some(nid) = &assigned {
            if let Some(node) = self.nodes.get_mut(nid) {
                node.total_storage_served_gb += size / (1024 * 1024 * 1024).max(1);
                node.total_earned_ubr += budget;
            }
            self.contributions.push(ContributionRecord {
                node_id: nid.clone(),
                owner: self.nodes.get(nid).map(|n| n.owner.clone()).unwrap_or_default(),
                contribution_type: "storage".into(),
                amount: size,
                ubr_earned: budget,
                timestamp: now(),
            });
        }
        deal
    }

    pub fn leaderboard(&self) -> Vec<&RegisteredNode> {
        let mut nodes: Vec<_> = self.nodes.values().collect();
        nodes.sort_by(|a, b| b.total_earned_ubr.cmp(&a.total_earned_ubr));
        nodes
    }
}

fn now() -> u64 {
    std::time::SystemTime::now().duration_since(std::time::UNIX_EPOCH).unwrap().as_secs()
}

pub type SharedDepinState = Arc<RwLock<DepinState>>;

pub fn create_depin_state() -> SharedDepinState {
    Arc::new(RwLock::new(DepinState::new()))
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ApiKey {
    pub key: String,
    pub did: String,
    pub owner: String,
    pub label: String,
    pub created_at: u64,
    pub last_used: u64,
    pub active: bool,
}

impl DepinState {
    pub fn generate_api_key(&mut self, did: &str, owner: &str, label: &str) -> ApiKey {
        let key_bytes: [u8; 32] = rand::random();
        let key = format!("ubk_{}", hex::encode(&key_bytes[..20]));
        let api_key = ApiKey {
            key: key.clone(),
            did: did.to_string(),
            owner: owner.to_string(),
            label: label.to_string(),
            created_at: now(),
            last_used: 0,
            active: true,
        };
        self.api_keys.insert(key, api_key.clone());
        api_key
    }

    pub fn validate_api_key(&mut self, key: &str) -> Option<&ApiKey> {
        if let Some(k) = self.api_keys.get_mut(key) {
            if k.active {
                k.last_used = now();
                return Some(k);
            }
        }
        None
    }

    pub fn list_api_keys(&self, did: &str) -> Vec<&ApiKey> {
        self.api_keys.values().filter(|k| k.did == did).collect()
    }

    pub fn revoke_api_key(&mut self, key: &str) -> bool {
        if let Some(k) = self.api_keys.get_mut(key) {
            k.active = false;
            true
        } else {
            false
        }
    }
}

// ============================== LABBOOK ON-CHAIN ==============================

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct OnChainCommit {
    pub commit_id: String,
    pub notebook_id: String,
    pub commit_hash: String,
    pub ipfs_cid: String,
    pub author: String,
    pub parent_hash: String,
    pub message: String,
    pub commit_type: String,
    pub branch: String,
    pub timestamp: u64,
}
