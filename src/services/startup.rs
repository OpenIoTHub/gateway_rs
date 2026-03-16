use crate::config::{self, get_config};
use crate::models::decode_unverified_token;
use crate::services::autosetup;
use crate::services::gateway_manager::get_gateway_manager;
use crate::utils::qr;

pub async fn start_with_token(token: &str) {
    match get_gateway_manager().add_server(token).await {
        Ok(()) => {
            tracing::info!("login success!");
        }
        Err(e) => {
            tracing::error!("login failed: {}, please re-login", e);
        }
    }
}

pub async fn start_with_config_file(config_path: &str) {
    tracing::info!("config file: {}", config_path);

    let gateway_config = match config::read_config_file(config_path) {
        Ok(c) => c,
        Err(e) => {
            tracing::error!("read config file failed: {}", e);
            return;
        }
    };

    // Update global config
    {
        let mut cfg = get_config().write().await;
        *cfg = gateway_config;
    }

    // Ensure UUID is valid
    {
        let mut cfg = get_config().write().await;
        if cfg.gatewayuuid.len() < 35 {
            cfg.gatewayuuid = uuid::Uuid::new_v4().to_string();
            if let Err(e) = config::write_config_file(&cfg, config_path) {
                tracing::error!("write config file failed: {}", e);
            }
        }
    }

    // Setup logging
    {
        let cfg = get_config().read().await;
        config::setup_logging(&cfg.logconfig);
    }

    // Login with tokens from config
    let token_map = {
        let cfg = get_config().read().await;
        cfg.loginwithtokenmap.clone()
    };

    if token_map.is_empty() {
        // Try auto login
        if let Err(e) = autosetup::auto_login_and_display_qr_code().await {
            tracing::warn!("auto login failed: {}", e);
        }
    }

    // Re-read token_map after potential auto-login
    let token_map = {
        let cfg = get_config().read().await;
        cfg.loginwithtokenmap.clone()
    };

    for (_run_id, token) in &token_map {
        if let Err(e) = get_gateway_manager().add_server(token).await {
            tracing::error!("add server failed: {}", e);
            continue;
        }
        match decode_unverified_token(token) {
            Ok(token_model) => {
                if let Err(e) = qr::display_qr_code_by_id(&token_model.run_id, &token_model.host) {
                    tracing::warn!("display QR code failed: {}", e);
                }
            }
            Err(e) => {
                tracing::warn!("decode token failed: {}", e);
            }
        }
    }
}
