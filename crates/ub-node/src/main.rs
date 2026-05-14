use clap::{Parser, Subcommand};
use tracing::info;

mod config;
mod node;

#[derive(Parser)]
#[command(name = "ub-node", about = "UB Chain node")]
struct Cli {
    #[command(subcommand)]
    command: Commands,
}

#[derive(Subcommand)]
enum Commands {
    /// Initialize genesis and data directory
    Init {
        #[arg(short, long, default_value = "data")]
        data_dir: String,
    },
    /// Run the node
    Run {
        #[arg(short, long, default_value = "9000")]
        rpc_port: u16,
        #[arg(short, long, default_value = "data")]
        data_dir: String,
    },
}

#[tokio::main]
async fn main() -> anyhow::Result<()> {
    tracing_subscriber::fmt()
        .with_env_filter(tracing_subscriber::EnvFilter::from_default_env()
            .add_directive("ub=info".parse()?))
        .init();

    let cli = Cli::parse();

    match cli.command {
        Commands::Init { data_dir } => {
            info!(data_dir, "Initializing UB Chain node");
            let genesis = ub_execution::create_genesis_block(1);
            info!(height = genesis.header.height, "Genesis block created");
            std::fs::create_dir_all(&data_dir)?;
            info!("Data directory created at {}", data_dir);
        }
        Commands::Run { rpc_port, data_dir } => {
            info!(rpc_port, data_dir, "Starting UB Chain node");
            let node = node::Node::new(rpc_port, &data_dir);
            node.start().await?;
        }
    }

    Ok(())
}
