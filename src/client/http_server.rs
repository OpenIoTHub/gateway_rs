use crate::config::get_config;
use crate::models::MDNSResult;
use crate::register;
use crate::services::http_handler;
use axum::{routing::get, Router};
use std::net::SocketAddr;

pub async fn start_http() {
    let port = {
        let cfg = get_config().read().await;
        cfg.http_service_port
    };

    let id = format!("gateway-rs@{}", uuid::Uuid::new_v4());
    register::register_service(MDNSResult {
        instance: "localhost-gateway-rs".to_string(),
        service: "_http._tcp".to_string(),
        domain: "local".to_string(),
        host_name: "localhost".to_string(),
        port,
        text: vec![
            "name=gateway-rs".to_string(),
            format!("id={}", id),
            "home-page=https://github.com/OpenIoTHub/gateway-rs".to_string(),
        ],
        ttl: 0,
        addr_ipv4: vec!["127.0.0.1".to_string()],
        addr_ipv6: vec![],
    })
    .await;

    let app = Router::new()
        .route("/", get(http_handler::index_handler))
        .route("/DisplayQrHandler", get(http_handler::display_qr_handler));

    let addr = SocketAddr::from(([0, 0, 0, 0], port));
    tracing::info!("HTTP listening on port: {}", port);

    let listener = match tokio::net::TcpListener::bind(addr).await {
        Ok(l) => l,
        Err(e) => {
            tracing::error!("HTTP bind failed: {}", e);
            return;
        }
    };

    if let Err(e) = axum::serve(listener, app).await {
        tracing::error!("HTTP server failed: {}", e);
    }
}
