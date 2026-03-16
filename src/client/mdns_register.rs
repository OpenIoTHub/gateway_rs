use crate::config::get_config;
use crate::info;
use crate::services::gateway_manager::get_gateway_manager;
use mdns_sd::{ServiceDaemon, ServiceInfo};
use std::collections::HashMap;

pub async fn register_gateway_mdns(grpc_port: u16) {
    let mac = get_first_mac().unwrap_or_else(|| "unknown".to_string());
    let (run_id, server_host) = get_gateway_manager()
        .get_login_info()
        .await
        .unwrap_or_default();

    let config_uuid = {
        let cfg = get_config().read().await;
        cfg.gatewayuuid.clone()
    };

    let instance_name = format!("OpenIoTHubGateway-{}", config_uuid);
    let service_type = "_openiothub-gateway._tcp.local.";

    let mdns = match ServiceDaemon::new() {
        Ok(m) => m,
        Err(e) => {
            tracing::error!("mDNS daemon creation failed: {}", e);
            return;
        }
    };

    let host_name = hostname::get()
        .ok()
        .and_then(|h| h.into_string().ok())
        .unwrap_or_else(|| "gateway-rs".to_string());

    let mut properties = HashMap::new();
    properties.insert("name".to_string(), "网关".to_string());
    properties.insert(
        "model".to_string(),
        "com.iotserv.services.gateway".to_string(),
    );
    properties.insert("mac".to_string(), mac);
    properties.insert("id".to_string(), config_uuid);
    properties.insert("run_id".to_string(), run_id);
    properties.insert("server_host".to_string(), server_host);
    properties.insert("author".to_string(), "Farry".to_string());
    properties.insert("email".to_string(), "newfarry@126.com".to_string());
    properties.insert(
        "home-page".to_string(),
        "https://github.com/OpenIoTHub".to_string(),
    );
    properties.insert(
        "firmware-respository".to_string(),
        "https://github.com/OpenIoTHub/gateway-rs".to_string(),
    );
    properties.insert(
        "firmware-version".to_string(),
        info::VERSION.to_string(),
    );

    let service_info = match ServiceInfo::new(
        service_type,
        &instance_name,
        &format!("{}.local.", host_name),
        "",
        grpc_port,
        Some(properties),
    ) {
        Ok(info) => info,
        Err(e) => {
            tracing::error!("mDNS service info creation failed: {}", e);
            return;
        }
    };

    match mdns.register(service_info) {
        Ok(_) => {
            tracing::info!("mDNS gateway registered: {}", instance_name);
        }
        Err(e) => {
            tracing::error!("mDNS registration failed: {}", e);
        }
    }

    let _ = tokio::signal::ctrl_c().await;
    let _ = mdns.shutdown();
}

fn get_first_mac() -> Option<String> {
    #[cfg(any(target_os = "linux", target_os = "macos"))]
    {
        if let Ok(output) = std::process::Command::new("ifconfig").output() {
            let stdout = String::from_utf8_lossy(&output.stdout);
            for line in stdout.lines() {
                let line = line.trim();
                if line.contains("ether ") {
                    let parts: Vec<&str> = line.split_whitespace().collect();
                    if let Some(idx) = parts.iter().position(|&s| s == "ether") {
                        if let Some(mac) = parts.get(idx + 1) {
                            return Some(mac.to_string());
                        }
                    }
                }
            }
        }
    }
    None
}
