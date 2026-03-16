use crate::config::{self, get_config};
use crate::services::gateway_manager::get_gateway_manager;
use crate::utils::qr;
use anyhow::Result;

pub mod pb {
    tonic::include_proto!("pb");
}

const IOT_MANAGER_ADDR: &str = "https://api.iot-manager.iothub.cloud:50051";

pub async fn auto_login_and_display_qr_code() -> Result<()> {
    let channel = tonic::transport::Channel::from_static(IOT_MANAGER_ADDR)
        .tls_config(tonic::transport::ClientTlsConfig::new().with_enabled_roots())?
        .connect()
        .await?;

    let mut client = pb::public_api_client::PublicApiClient::new(channel);
    let response = client
        .generate_jwt_qr_code_pair(tonic::Request::new(()))
        .await?;
    let pair = response.into_inner();

    get_gateway_manager().add_server(&pair.gateway_jwt).await?;

    let qr_url = url::Url::parse(&pair.qr_code_for_mobile_add)?;
    let params: std::collections::HashMap<_, _> = qr_url.query_pairs().collect();
    let host = params
        .get("host")
        .map(|s| s.to_string())
        .unwrap_or_default();
    let run_id = params
        .get("id")
        .map(|s| s.to_string())
        .ok_or_else(|| anyhow::anyhow!("url id is empty in QRCodeForMobileAdd"))?;

    {
        let mut cfg = get_config().write().await;
        cfg.loginwithtokenmap
            .insert(run_id.clone(), pair.gateway_jwt.clone());
        let config_path = config::default_config_file_path();
        if let Err(e) = config::write_config_file(&cfg, &config_path) {
            tracing::error!("save config failed: {}", e);
        }
    }

    qr::display_qr_code_by_id(&run_id, &host)?;
    Ok(())
}
