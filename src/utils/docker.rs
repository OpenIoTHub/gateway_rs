use crate::models::MDNSResult;
use anyhow::Result;

#[cfg(feature = "docker")]
pub async fn get_containers_services() -> Result<Vec<MDNSResult>> {
    use bollard::Docker;
    use bollard::container::ListContainersOptions;

    let docker = Docker::connect_with_local_defaults()?;

    let options = Some(ListContainersOptions::<String> {
        all: true,
        ..Default::default()
    });

    let containers = docker.list_containers(options).await?;
    let mut results = Vec::new();

    for container in containers {
        let mut port: u16 = 0;
        if let Some(ports) = &container.ports {
            for port_info in ports {
                let is_tcp = port_info.typ.as_ref().map_or(false, |t| {
                    format!("{:?}", t).to_lowercase().contains("tcp")
                });
                if is_tcp {
                    if let Some(public_port) = port_info.public_port {
                        port = public_port as u16;
                    }
                }
            }
        }

        let name = container
            .names
            .as_ref()
            .and_then(|names| names.first())
            .map(|n| n.trim_start_matches('/').to_string())
            .unwrap_or_else(|| "Docker Service".to_string());

        let id = container.id.clone().unwrap_or_default();

        results.push(MDNSResult {
            instance: id.clone(),
            service: "_http._tcp".to_string(),
            domain: "local".to_string(),
            host_name: "localhost".to_string(),
            port,
            text: vec![format!("name={}", name), format!("id={}", id)],
            ttl: 0,
            addr_ipv4: vec!["127.0.0.1".to_string()],
            addr_ipv6: vec![],
        });
    }

    Ok(results)
}

#[cfg(not(feature = "docker"))]
pub async fn get_containers_services() -> Result<Vec<MDNSResult>> {
    Ok(Vec::new())
}
