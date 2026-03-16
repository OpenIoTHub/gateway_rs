use crate::models::{GatewayConfig, LogConfig};
use anyhow::Result;
use std::path::Path;
use std::path::PathBuf;
use std::sync::OnceLock;
use tokio::sync::RwLock;
use tracing_subscriber::fmt::writer::MakeWriterExt;

pub static CONFIG: OnceLock<RwLock<GatewayConfig>> = OnceLock::new();
static CONFIG_PATH: OnceLock<RwLock<String>> = OnceLock::new();

pub fn get_config() -> &'static RwLock<GatewayConfig> {
    CONFIG.get_or_init(|| RwLock::new(GatewayConfig::default()))
}

pub fn get_config_path() -> &'static RwLock<String> {
    CONFIG_PATH.get_or_init(|| RwLock::new(default_config_file_path()))
}

pub async fn set_config_path(path: &str) {
    let mut p = get_config_path().write().await;
    *p = path.to_string();
}

pub async fn save_config() -> Result<()> {
    let cfg = get_config().read().await;
    let path = get_config_path().read().await;
    write_config_file(&cfg, &path)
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

pub fn setup_logging(log_config: &Option<LogConfig>) {
    let env_filter = tracing_subscriber::EnvFilter::try_from_default_env()
        .unwrap_or_else(|_| tracing_subscriber::EnvFilter::new("info"));

    let enable_stdout = log_config
        .as_ref()
        .map(|c| c.enablestdout)
        .unwrap_or(true);

    let log_file_path = log_config
        .as_ref()
        .map(|c| c.logfilepath.clone())
        .unwrap_or_default();

    if !log_file_path.is_empty() {
        let file_path = std::path::Path::new(&log_file_path);
        let dir = file_path.parent().unwrap_or(std::path::Path::new("."));
        let file_name = file_path
            .file_name()
            .unwrap_or(std::ffi::OsStr::new("gateway-rs.log"));
        let file_appender = tracing_appender::rolling::never(dir, file_name);

        if enable_stdout {
            let (non_blocking, _guard) = tracing_appender::non_blocking(file_appender);
            std::mem::forget(_guard);
            let _ = tracing_subscriber::fmt()
                .with_env_filter(env_filter)
                .with_target(false)
                .with_writer(non_blocking.and(std::io::stdout))
                .try_init();
        } else {
            let (non_blocking, _guard) = tracing_appender::non_blocking(file_appender);
            std::mem::forget(_guard);
            let _ = tracing_subscriber::fmt()
                .with_env_filter(env_filter)
                .with_target(false)
                .with_writer(non_blocking)
                .try_init();
        }
    } else if enable_stdout {
        let _ = tracing_subscriber::fmt()
            .with_env_filter(env_filter)
            .with_target(false)
            .try_init();
    }
}
