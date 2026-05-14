use axum::{Router, routing::{get, post}, Extension};
use tower_http::cors::CorsLayer;
use tracing::info;
use crate::methods::{chain, transaction, object, depin};
use crate::state::SharedChainState;
use crate::depin_state::SharedDepinState;

pub struct RpcServer {
    port: u16,
}

impl RpcServer {
    pub fn new(port: u16) -> Self {
        Self { port }
    }

    pub async fn start(&self, chain_state: SharedChainState, depin_state: SharedDepinState) -> anyhow::Result<()> {
        let app = Router::new()
            // Chain
            .route("/rpc/chain_id", get(chain::chain_id))
            .route("/rpc/latest_height", get(chain::latest_height))
            .route("/rpc/chain_status", get(chain::chain_status))
            .route("/rpc/difficulty", get(chain::get_difficulty))
            .route("/rpc/recent_blocks", get(chain::recent_blocks))
            .route("/rpc/send_transaction", post(transaction::send_transaction))
            .route("/rpc/submit_block", post(transaction::submit_block))
            .route("/rpc/object/{id}", get(object::get_object))
            // DePIN
            .route("/rpc/depin/register_node", post(depin::register_node))
            .route("/rpc/depin/heartbeat", post(depin::heartbeat))
            .route("/rpc/depin/submit_task", post(depin::submit_task))
            .route("/rpc/depin/complete_task", post(depin::complete_task))
            .route("/rpc/depin/create_storage_deal", post(depin::create_storage_deal))
            .route("/rpc/depin/nodes", get(depin::list_nodes))
            .route("/rpc/depin/tasks", get(depin::list_tasks))
            .route("/rpc/depin/deals", get(depin::list_deals))
            .route("/rpc/depin/leaderboard", get(depin::leaderboard))
            .route("/rpc/depin/contributions", get(depin::contributions))
            .route("/rpc/depin/network_stats", get(depin::network_stats))
            .route("/rpc/infra/compute_stats", get(depin::compute_stats))
            .route("/rpc/infra/storage_stats", get(depin::storage_stats))
            .route("/rpc/infra/node_health", get(depin::node_health))
            .route("/rpc/labbook/record_commit", post(depin::record_commit))
            .route("/rpc/labbook/commits", get(depin::list_commits))
            .route("/rpc/depin/api_key/generate", post(depin::generate_api_key))
            .route("/rpc/depin/api_key/validate", post(depin::validate_api_key))
            .route("/rpc/depin/api_key/revoke", post(depin::revoke_api_key))
            .route("/rpc/depin/api_key/list", post(depin::list_api_keys))
            .route("/rpc/depin/auth_register_node", post(depin::auth_register_node))
            .layer(Extension(chain_state))
            .layer(Extension(depin_state))
            .layer(CorsLayer::permissive());

        let addr = format!("0.0.0.0:{}", self.port);
        info!(addr, "RPC server starting");
        let listener = tokio::net::TcpListener::bind(&addr).await?;
        axum::serve(listener, app).await?;
        Ok(())
    }
}
