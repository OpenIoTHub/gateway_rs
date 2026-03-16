use clap::{Parser, Subcommand};
use gateway_rs::{
    client,
    config::{self},
    info,
    services::startup,
};

#[derive(Parser)]
#[command(name = "gateway-rs")]
#[command(about = "OpenIoTHub Gateway - Rust implementation")]
#[command(version = info::VERSION)]
struct Cli {
    /// Config file path
    #[arg(short, long, env = "GatewayConfigFilePath")]
    config: Option<String>,

    /// Login server by gateway token
    #[arg(short, long, env = "GatewayLoginToken")]
    token: Option<String>,

    #[command(subcommand)]
    command: Option<Commands>,
}

#[derive(Subcommand)]
enum Commands {
    /// Initialize config file
    Init {
        /// Config file path
        #[arg(short, long)]
        config: Option<String>,
    },
    /// Test command
    Test,
}

#[tokio::main]
async fn main() {
    let cli = Cli::parse();

    // Handle subcommands
    if let Some(command) = &cli.command {
        match command {
            Commands::Init { config: cfg_path } => {
                let default_path = config::default_config_file_path();
                let path = cfg_path
                    .as_deref()
                    .or(cli.config.as_deref())
                    .unwrap_or(&default_path);
                config::init_config_file(path);
                return;
            }
            Commands::Test => {
                println!("ok");
                return;
            }
        }
    }

    // Default logging setup
    config::setup_logging(&None);

    info::print_logo();

    let config_path = cli
        .config
        .unwrap_or_else(|| config::default_config_file_path());

    client::grpc_server::IS_LIBRARY.store(false, std::sync::atomic::Ordering::Relaxed);

    if let Some(token) = cli.token {
        startup::start_with_token(&token).await;
    } else {
        if !std::path::Path::new(&config_path).exists() {
            config::init_config_file(&config_path);
        }
        startup::start_with_config_file(&config_path).await;
    }

    tokio::spawn(client::run());

    // Block forever
    tokio::signal::ctrl_c()
        .await
        .expect("failed to listen for ctrl+c");
    tracing::info!("shutting down...");
}
