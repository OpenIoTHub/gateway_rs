use crate::models::MDNSResult;
use std::sync::Arc;
use tokio::sync::RwLock;

static REGISTERED_SERVICES: std::sync::OnceLock<Arc<RwLock<Vec<MDNSResult>>>> =
    std::sync::OnceLock::new();

fn get_services_store() -> &'static Arc<RwLock<Vec<MDNSResult>>> {
    REGISTERED_SERVICES.get_or_init(|| Arc::new(RwLock::new(Vec::new())))
}

pub async fn register_service(entry: MDNSResult) {
    let mut services = get_services_store().write().await;
    services.push(entry);
}

pub async fn get_registered_services() -> Vec<MDNSResult> {
    let services = get_services_store().read().await;
    let result = services.clone();

    #[cfg(feature = "docker")]
    {
        let mut result = result;
        match crate::utils::docker::get_containers_services().await {
            Ok(docker_services) => result.extend(docker_services),
            Err(e) => {
                tracing::debug!("get docker services failed: {}", e);
            }
        }
        return result;
    }

    #[allow(unreachable_code)]
    result
}
