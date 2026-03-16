use crate::models::MDNSResult;
use std::sync::Arc;
use tokio::sync::RwLock;

static REGISTERED_SERVICES: std::sync::OnceLock<Arc<RwLock<Vec<MDNSResult>>>> =
    std::sync::OnceLock::new();

fn get_services_store() -> &'static Arc<RwLock<Vec<MDNSResult>>> {
    REGISTERED_SERVICES.get_or_init(|| Arc::new(RwLock::new(Vec::new())))
}

pub async fn register_service(
    instance: &str,
    service: &str,
    domain: &str,
    hostname: &str,
    port: u16,
    text: Vec<String>,
    ttl: u32,
    addr_ipv4: Vec<String>,
    addr_ipv6: Vec<String>,
) {
    let result = MDNSResult {
        instance: instance.to_string(),
        service: service.to_string(),
        domain: domain.to_string(),
        host_name: hostname.to_string(),
        port,
        text,
        ttl,
        addr_ipv4,
        addr_ipv6,
    };
    let mut services = get_services_store().write().await;
    services.push(result);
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
