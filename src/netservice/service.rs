use crate::chans;
use crate::models::*;
use crate::protocol;
use crate::register;
use anyhow::Result;
use std::net::SocketAddr;
use tokio::io::{AsyncRead, AsyncWrite};
use tokio::net::{TcpStream, UdpSocket};

pub async fn service_hdl<S>(mut stream: S, service: &NewService) -> Result<()>
where
    S: AsyncRead + AsyncWrite + Unpin + Send + 'static,
{
    match service.r#type.as_str() {
        "tap" => {
            new_tap(stream, service).await
        }
        "tun" => {
            new_tun(stream, service).await
        }
        "mDNSFind" => find_all_mdns(stream, service).await,
        "scanPort" => scan_port(stream, service).await,
        "ListenMulticastUDP" => listen_multicast_udp(stream, service).await,
        "GetSystemStatus" => get_system_status(stream, service).await,
        "GetIPv6Addr" => get_ipv6_addr(stream, service).await,
        _ => {
            let resp = Message::JsonResponse(JsonResponse {
                code: 1,
                msg: "Failed".to_string(),
                result: "Unknown service type".to_string(),
            });
            protocol::write_msg(&mut stream, &resp).await?;
            Ok(())
        }
    }
}

pub async fn check_tcp_udp_tls_async(conn_type: &str, addr: &str) -> (i32, String) {
    match conn_type {
        "tcp" => {
            match tokio::time::timeout(
                std::time::Duration::from_secs(1),
                TcpStream::connect(addr),
            )
            .await
            {
                Ok(Ok(_)) => (0, String::new()),
                Ok(Err(e)) => (1, e.to_string()),
                Err(_) => (1, "connection timeout".to_string()),
            }
        }
        "udp" => {
            let local: SocketAddr = "0.0.0.0:0".parse().unwrap();
            match UdpSocket::bind(local).await {
                Ok(sock) => match sock.connect(addr).await {
                    Ok(_) => (0, String::new()),
                    Err(e) => (1, e.to_string()),
                },
                Err(e) => (1, e.to_string()),
            }
        }
        "tls" => match TcpStream::connect(addr).await {
            Ok(tcp) => {
                let connector = match native_tls::TlsConnector::new() {
                    Ok(c) => tokio_native_tls::TlsConnector::from(c),
                    Err(e) => return (1, e.to_string()),
                };
                let host = addr.split(':').next().unwrap_or(addr);
                match connector.connect(host, tcp).await {
                    Ok(_) => (0, String::new()),
                    Err(e) => (1, e.to_string()),
                }
            }
            Err(e) => (1, e.to_string()),
        },
        _ => (1, "type not tcp, udp or tls".to_string()),
    }
}

async fn find_all_mdns<S>(mut stream: S, service: &NewService) -> Result<()>
where
    S: AsyncRead + AsyncWrite + Unpin + Send + 'static,
{
    let config: FindmDNS = serde_json::from_str(&service.config)?;
    let mut results: Vec<MDNSResult> = Vec::new();

    let mdns = mdns_sd::ServiceDaemon::new()?;
    let service_type = config.service.clone();
    let receiver = mdns.browse(&service_type)?;

    let timeout = std::time::Duration::from_millis(config.second * 250);
    let deadline = tokio::time::Instant::now() + timeout;

    loop {
        if tokio::time::Instant::now() >= deadline {
            break;
        }
        let recv = receiver.clone();
        if let Ok(Ok(mdns_sd::ServiceEvent::ServiceResolved(info))) =
            tokio::task::spawn_blocking(move || {
                recv.recv_timeout(std::time::Duration::from_millis(100))
            })
            .await
        {
            let ipv4: Vec<String> = info
                .get_addresses_v4()
                .iter()
                .map(|a| a.to_string())
                .collect();
            let ipv6: Vec<String> = info
                .get_addresses()
                .iter()
                .filter(|a| a.is_ipv6())
                .map(|a| a.to_string())
                .collect();
            results.push(MDNSResult {
                instance: info.get_fullname().to_string(),
                service: info.get_type().to_string(),
                domain: "local".to_string(),
                host_name: info.get_hostname().to_string(),
                port: info.get_port(),
                text: info
                    .get_properties()
                    .iter()
                    .map(|p| format!("{}={}", p.key(), p.val_str()))
                    .collect(),
                ttl: 0,
                addr_ipv4: ipv4,
                addr_ipv6: ipv6,
            });
        }
    }
    let _ = mdns.shutdown();

    // Add registered services
    let registered = register::get_registered_services().await;
    if config.service == "_services._dns-sd._udp" {
        let mut seen_types = std::collections::HashSet::new();
        for svc in &registered {
            if seen_types.insert(svc.service.clone()) {
                results.push(MDNSResult {
                    instance: format!("{}.local", svc.service),
                    service: "_services._dns-sd._udp".to_string(),
                    domain: "local".to_string(),
                    host_name: String::new(),
                    port: 0,
                    text: Vec::new(),
                    ttl: 0,
                    addr_ipv4: Vec::new(),
                    addr_ipv6: Vec::new(),
                });
            }
        }
    } else {
        results.extend(registered);
    }

    let rst_bytes = serde_json::to_string(&results)?;
    let resp = Message::JsonResponse(JsonResponse {
        code: 0,
        msg: "Success".to_string(),
        result: rst_bytes,
    });
    protocol::write_msg(&mut stream, &resp).await?;
    Ok(())
}

async fn scan_port<S>(mut stream: S, service: &NewService) -> Result<()>
where
    S: AsyncRead + AsyncWrite + Unpin + Send + 'static,
{
    let config: ScanPort = serde_json::from_str(&service.config)?;
    let mut tasks = Vec::new();
    for port in config.start_port..=config.end_port {
        let host = config.host.clone();
        tasks.push(tokio::spawn(async move {
            let addr = format!("{}:{}", host, port);
            match tokio::time::timeout(
                std::time::Duration::from_secs(1),
                TcpStream::connect(&addr),
            )
            .await
            {
                Ok(Ok(_)) => Some(port),
                _ => None,
            }
        }));
    }

    let mut open_ports = Vec::new();
    for task in tasks {
        if let Ok(Some(port)) = task.await {
            open_ports.push(port);
        }
    }

    let rst_bytes = serde_json::to_string(&open_ports)?;
    let resp = Message::JsonResponse(JsonResponse {
        code: 0,
        msg: "Success".to_string(),
        result: rst_bytes,
    });
    protocol::write_msg(&mut stream, &resp).await?;
    Ok(())
}

async fn listen_multicast_udp<S>(stream: S, service: &NewService) -> Result<()>
where
    S: AsyncRead + AsyncWrite + Unpin + Send + 'static,
{
    let parts: Vec<&str> = service.config.splitn(2, ':').collect();
    if parts.len() != 2 {
        anyhow::bail!("invalid multicast config format, expected host:port");
    }
    let host = parts[0];
    let port: u16 = parts[1].parse()?;

    let addr: SocketAddr = format!("0.0.0.0:{}", port).parse()?;
    let socket = socket2::Socket::new(
        socket2::Domain::IPV4,
        socket2::Type::DGRAM,
        Some(socket2::Protocol::UDP),
    )?;
    socket.set_reuse_address(true)?;
    socket.bind(&addr.into())?;

    let multicast_addr: std::net::Ipv4Addr = host.parse()?;
    socket.join_multicast_v4(&multicast_addr, &std::net::Ipv4Addr::UNSPECIFIED)?;
    socket.set_nonblocking(true)?;

    let udp = UdpSocket::from_std(socket.into())?;

    let (mut stream_read, mut stream_write) = tokio::io::split(stream);
    let udp = std::sync::Arc::new(udp);
    let udp_recv = udp.clone();

    let host_owned = host.to_string();
    let recv_task = tokio::spawn(async move {
        let mut buf = vec![0u8; 2048];
        while let Ok((n, _)) = udp_recv.recv_from(&mut buf).await {
            if tokio::io::AsyncWriteExt::write_all(&mut stream_write, &buf[..n])
                .await
                .is_err()
            {
                break;
            }
        }
    });

    let send_task = tokio::spawn(async move {
        let mut buf = vec![0u8; 2048];
        loop {
            match tokio::io::AsyncReadExt::read(&mut stream_read, &mut buf).await {
                Ok(0) | Err(_) => break,
                Ok(n) => {
                    let target: SocketAddr = format!("{}:{}", host_owned, port).parse().unwrap();
                    let _ = udp.send_to(&buf[..n], target).await;
                }
            }
        }
    });

    tokio::select! {
        _ = recv_task => {},
        _ = send_task => {},
    }
    Ok(())
}

async fn get_system_status<S>(mut stream: S, _service: &NewService) -> Result<()>
where
    S: AsyncRead + AsyncWrite + Unpin + Send + 'static,
{
    #[cfg(not(target_os = "ios"))]
    {
        get_system_status_full(&mut stream).await
    }
    #[cfg(target_os = "ios")]
    {
        get_system_status_stub(&mut stream).await
    }
}

#[cfg(target_os = "ios")]
async fn get_system_status_stub<S>(stream: &mut S) -> Result<()>
where
    S: AsyncRead + AsyncWrite + Unpin + Send + 'static,
{
    let mut stat_map = serde_json::Map::new();
    stat_map.insert("code".into(), serde_json::json!(1));
    stat_map.insert("message".into(), serde_json::json!("failed"));
    let rst_bytes = serde_json::to_string(&stat_map)?;
    let resp = Message::JsonResponse(JsonResponse {
        code: 1,
        msg: "Success".to_string(),
        result: rst_bytes,
    });
    protocol::write_msg(stream, &resp).await?;
    Ok(())
}

#[cfg(not(target_os = "ios"))]
async fn get_system_status_full<S>(stream: &mut S) -> Result<()>
where
    S: AsyncRead + AsyncWrite + Unpin + Send + 'static,
{
    use sysinfo::System;
    let mut sys = System::new_all();
    sys.refresh_all();

    let mut stat_map = serde_json::Map::new();

    let mut host_map = serde_json::Map::new();
    host_map.insert("uptime".into(), serde_json::json!(System::uptime()));
    host_map.insert("bootTime".into(), serde_json::json!(System::boot_time()));
    host_map.insert("procs".into(), serde_json::json!(sys.processes().len()));
    host_map.insert(
        "os".into(),
        serde_json::json!(System::name().unwrap_or_default()),
    );
    host_map.insert(
        "platform".into(),
        serde_json::json!(System::long_os_version().unwrap_or_default()),
    );
    host_map.insert(
        "platformVersion".into(),
        serde_json::json!(System::os_version().unwrap_or_default()),
    );
    host_map.insert(
        "kernelVersion".into(),
        serde_json::json!(System::kernel_version().unwrap_or_default()),
    );
    host_map.insert(
        "kernelArch".into(),
        serde_json::json!(System::cpu_arch()),
    );
    stat_map.insert("hosts".into(), serde_json::Value::Object(host_map));

    let mut mem_map = serde_json::Map::new();
    mem_map.insert("total".into(), serde_json::json!(sys.total_memory()));
    mem_map.insert(
        "available".into(),
        serde_json::json!(sys.available_memory()),
    );
    mem_map.insert("used".into(), serde_json::json!(sys.used_memory()));
    mem_map.insert("free".into(), serde_json::json!(sys.free_memory()));
    let used_pct = if sys.total_memory() > 0 {
        (sys.used_memory() as f64 / sys.total_memory() as f64) * 100.0
    } else {
        0.0
    };
    mem_map.insert("usedPercent".into(), serde_json::json!(used_pct));
    mem_map.insert("buffers".into(), serde_json::json!(0));
    mem_map.insert("shared".into(), serde_json::json!(0));
    mem_map.insert("cached".into(), serde_json::json!(0));
    stat_map.insert("mems".into(), serde_json::Value::Object(mem_map));

    let mut seen_models = std::collections::HashMap::<String, usize>::new();
    for cpu in sys.cpus() {
        *seen_models.entry(cpu.brand().to_string()).or_insert(0) += 1;
    }
    let cpus: Vec<serde_json::Value> = seen_models
        .into_iter()
        .enumerate()
        .map(|(i, (model, cores))| {
            serde_json::json!({
                "cpu": i + 1,
                "cores": cores,
                "modelName": model,
            })
        })
        .collect();
    stat_map.insert("cpus".into(), serde_json::Value::Array(cpus));

    let networks = sysinfo::Networks::new_with_refreshed_list();
    let ios: Vec<serde_json::Value> = networks
        .iter()
        .map(|(name, data)| {
            serde_json::json!({
                "ioName": name,
                "bytesSent": data.total_transmitted(),
                "bytesRecv": data.total_received(),
                "packetsSent": data.total_packets_transmitted(),
                "packetsRecv": data.total_packets_received(),
            })
        })
        .collect();
    stat_map.insert("ios".into(), serde_json::Value::Array(ios));

    let disks = sysinfo::Disks::new_with_refreshed_list();
    let disk_arr: Vec<serde_json::Value> = disks
        .iter()
        .map(|disk| {
            let total = disk.total_space();
            let free = disk.available_space();
            let used = total.saturating_sub(free);
            let used_pct = if total > 0 {
                (used as f64 / total as f64) * 100.0
            } else {
                0.0
            };
            serde_json::json!({
                "disk": disk.mount_point().to_string_lossy(),
                "total": total,
                "free": free,
                "used": used,
                "usedPercent": used_pct,
            })
        })
        .collect();
    stat_map.insert("disks".into(), serde_json::Value::Array(disk_arr));

    stat_map.insert("code".into(), serde_json::json!(0));
    stat_map.insert("message".into(), serde_json::json!("success"));

    let rst_bytes = serde_json::to_string(&stat_map)?;
    let resp = Message::JsonResponse(JsonResponse {
        code: 0,
        msg: "Success".to_string(),
        result: rst_bytes,
    });
    protocol::write_msg(stream, &resp).await?;
    Ok(())
}

async fn get_ipv6_addr<S>(mut stream: S, service: &NewService) -> Result<()>
where
    S: AsyncRead + AsyncWrite + Unpin + Send + 'static,
{
    let remote_config: Ipv6ClientHandleTask = serde_json::from_str(&service.config)?;

    let _ = chans::get_client_task_tx().send(remote_config).await;

    let ipv6_addr = get_public_ipv6().await.unwrap_or_default();
    let ipv6_listen_port =
        crate::IPV6_LISTEN_PORT.load(std::sync::atomic::Ordering::Relaxed);

    let ipv6_info = Ipv6ClientHandleTask {
        run_id: String::new(),
        ipv6_addr_ip: ipv6_addr,
        ipv6_addr_port: ipv6_listen_port,
    };

    let rst_bytes = serde_json::to_string(&ipv6_info)?;
    let resp = Message::JsonResponse(JsonResponse {
        code: 0,
        msg: "Success".to_string(),
        result: rst_bytes,
    });
    protocol::write_msg(&mut stream, &resp).await?;
    Ok(())
}

async fn get_public_ipv6() -> Option<String> {
    match tokio::net::TcpStream::connect("[2001:4860:4860::8888]:80").await {
        Ok(stream) => {
            if let Ok(local_addr) = stream.local_addr() {
                return Some(local_addr.ip().to_string());
            }
            None
        }
        Err(_) => None,
    }
}

// ======================== TUN/TAP ========================

#[derive(serde::Deserialize)]
struct TunTapIpConfig {
    #[serde(default)]
    ip: String,
    #[serde(default)]
    mask: String,
}

fn parse_tuntap_ip(config_str: &str, default_ip: &str, default_mask: &str) -> (String, String) {
    if config_str.is_empty() {
        return (default_ip.to_string(), default_mask.to_string());
    }
    match serde_json::from_str::<TunTapIpConfig>(config_str) {
        Ok(cfg) => {
            let ip = if cfg.ip.is_empty() { default_ip.to_string() } else { cfg.ip };
            let mask = if cfg.mask.is_empty() { default_mask.to_string() } else { cfg.mask };
            (ip, mask)
        }
        Err(_) => (default_ip.to_string(), default_mask.to_string()),
    }
}

#[cfg(feature = "tuntap")]
async fn new_tap<S>(stream: S, service: &NewService) -> Result<()>
where
    S: AsyncRead + AsyncWrite + Unpin + Send + 'static,
{
    let (ip, mask) = parse_tuntap_ip(&service.config, "192.168.69.1", "255.255.255.0");
    tracing::info!(ip = %ip, mask = %mask, "creating TAP interface");
    let device = tun_rs::DeviceBuilder::new()
        .ipv4(ip, mask, None)
        .build_async()?;

    tun_device_bridge(stream, device).await
}

#[cfg(feature = "tuntap")]
async fn new_tun<S>(stream: S, service: &NewService) -> Result<()>
where
    S: AsyncRead + AsyncWrite + Unpin + Send + 'static,
{
    let (ip, mask) = parse_tuntap_ip(&service.config, "10.0.0.1", "255.255.255.0");
    tracing::info!(ip = %ip, mask = %mask, "creating TUN interface");
    let device = tun_rs::DeviceBuilder::new()
        .ipv4(ip, mask, None)
        .build_async()?;

    tun_device_bridge(stream, device).await
}

#[cfg(feature = "tuntap")]
async fn tun_device_bridge<S>(stream: S, device: tun_rs::AsyncDevice) -> Result<()>
where
    S: AsyncRead + AsyncWrite + Unpin + Send + 'static,
{
    let device = std::sync::Arc::new(device);
    let dev_send = device.clone();
    let dev_recv = device;

    let (mut stream_read, mut stream_write) = tokio::io::split(stream);

    let to_dev = tokio::spawn(async move {
        let mut buf = vec![0u8; 65536];
        loop {
            let n = match tokio::io::AsyncReadExt::read(&mut stream_read, &mut buf).await {
                Ok(0) | Err(_) => break,
                Ok(n) => n,
            };
            if dev_send.send(&buf[..n]).await.is_err() {
                break;
            }
        }
    });

    let from_dev = tokio::spawn(async move {
        let mut buf = vec![0u8; 65536];
        loop {
            let n = match dev_recv.recv(&mut buf).await {
                Ok(0) => break,
                Ok(n) => n,
                Err(_) => break,
            };
            if tokio::io::AsyncWriteExt::write_all(&mut stream_write, &buf[..n])
                .await
                .is_err()
            {
                break;
            }
        }
    });

    tokio::select! {
        _ = to_dev => {},
        _ = from_dev => {},
    }
    Ok(())
}

#[cfg(not(feature = "tuntap"))]
async fn new_tap<S>(mut stream: S, _service: &NewService) -> Result<()>
where
    S: AsyncRead + AsyncWrite + Unpin + Send + 'static,
{
    let resp = Message::JsonResponse(JsonResponse {
        code: 1,
        msg: "Failed".to_string(),
        result: "TUN/TAP not compiled (enable 'tuntap' feature)".to_string(),
    });
    protocol::write_msg(&mut stream, &resp).await?;
    Ok(())
}

#[cfg(not(feature = "tuntap"))]
async fn new_tun<S>(mut stream: S, _service: &NewService) -> Result<()>
where
    S: AsyncRead + AsyncWrite + Unpin + Send + 'static,
{
    let resp = Message::JsonResponse(JsonResponse {
        code: 1,
        msg: "Failed".to_string(),
        result: "TUN/TAP not compiled (enable 'tuntap' feature)".to_string(),
    });
    protocol::write_msg(&mut stream, &resp).await?;
    Ok(())
}
