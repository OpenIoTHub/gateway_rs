use crate::models::{GatewayConfig, LogConfig};
use anyhow::Result;
use std::path::Path;
use std::path::PathBuf;
use std::sync::OnceLock;
use tokio::sync::RwLock;

pub static CONFIG: OnceLock<RwLock<GatewayConfig>> = OnceLock::new();

pub fn get_config() -> &'static RwLock<GatewayConfig> {
    CONFIG.get_or_init(|| RwLock::new(GatewayConfig::default()))
}

pub const CONFIG_FILE_NAME: &str = "gateway-go.yaml";

pub fn default_config_file_path() -> String {
    if let Ok(snap_data) = std::env::var("SNAP_USER_DATA") {
        let p = PathBuf::from(snap_data).join(CONFIG_FILE_NAME);
        return p.to_string_lossy().into_owned();
    }
    format!("./{}", CONFIG_FILE_NAME)
}

pub fn write_config_file(config: &GatewayConfig, path: &str) -> Result<()> {
    let yaml = serde_yaml::to_string(config)?;
    if let Some(parent) = Path::new(path).parent() {
        if parent != Path::new("") && parent != Path::new(".") {
            std::fs::create_dir_all(parent)?;
        }
    }
    std::fs::write(path, yaml)?;
    Ok(())
}

pub fn init_config_file(path: &str) {
    let config = GatewayConfig::default();
    match write_config_file(&config, path) {
        Ok(()) => {
            println!("config created: {}", path);
        }
        Err(e) => {
            eprintln!("failed to create config file: {}", e);
        }
    }
}

pub fn read_config_file(path: &str) -> Result<GatewayConfig> {
    let content = std::fs::read_to_string(path)?;
    let config: GatewayConfig = serde_yaml::from_str(&content)?;
    Ok(config)
}

pub fn setup_logging(_log_config: &Option<LogConfig>) {
    let _ = tracing_subscriber::fmt()
        .with_env_filter(
            tracing_subscriber::EnvFilter::try_from_default_env()
                .unwrap_or_else(|_| tracing_subscriber::EnvFilter::new("info")),
        )
        .with_target(false)
        .try_init();
}
