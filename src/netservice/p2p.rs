use crate::models::*;
use crate::protocol;
use anyhow::Result;
use std::net::SocketAddr;
use tokio::io::{AsyncRead, AsyncWrite};
use tokio::net::UdpSocket;
use tokio_kcp::{KcpConfig, KcpListener, KcpNoDelayConfig, KcpStream};
use tokio_util::compat::TokioAsyncReadCompatExt;
use yamux::{Config, Connection, Mode};

const HOLE_PUNCH_PACKET: &[u8] = b"packFromPeer";
const GET_IP_PORT_PACKET: &[u8] = b"getIpPort";
const HOLE_PUNCH_REPEAT: usize = 5;

fn kcp_config() -> KcpConfig {
    KcpConfig {
        mtu: 1350,
        nodelay: KcpNoDelayConfig {
            nodelay: false,
            interval: 100,
            resend: 1,
            nc: true,
        },
        wnd_size: (128, 256),
        session_expire: std::time::Duration::from_secs(60),
        flush_write: true,
        flush_acks_input: false,
        stream: true,
        allow_recv_empty_packet: false,
    }
}

/// Query the cloud server's UDP API to discover our external (public) IP and port.
async fn get_external_addr(
    socket: &UdpSocket,
    token: &TokenClaims,
) -> Result<SocketAddr> {
    let host_port = format!("{}:{}", token.host, token.udp_api_port);
    let api_addr: SocketAddr = tokio::net::lookup_host(&host_port)
        .await
        .map_err(|e| anyhow::anyhow!("failed to resolve UDP API addr '{}': {}", host_port, e))?
        .next()
        .ok_or_else(|| anyhow::anyhow!("DNS resolved no addresses for '{}'", host_port))?;

    socket.send_to(GET_IP_PORT_PACKET, api_addr).await?;

    let mut buf = [0u8; 256];
    let deadline = tokio::time::Instant::now() + std::time::Duration::from_secs(3);
    let n = tokio::time::timeout_at(deadline, socket.recv(&mut buf)).await??;

    let ip_port_str = std::str::from_utf8(&buf[..n])?;
    let addr: SocketAddr = ip_port_str
        .parse()
        .map_err(|e| anyhow::anyhow!("failed to parse external addr '{}': {}", ip_port_str, e))?;

    tracing::info!(external_addr = %addr, "discovered external UDP address");
    Ok(addr)
}

/// Send UDP hole-punch packets to the peer's external and intranet addresses.
async fn send_hole_punch(socket: &UdpSocket, peer: &RemoteNetInfo) {
    let targets: Vec<SocketAddr> = [
        (peer.external_ip.as_str(), peer.external_port),
        (peer.intranet_ip.as_str(), peer.intranet_port),
    ]
    .iter()
    .filter_map(|(ip, port)| format!("{}:{}", ip, port).parse().ok())
    .collect();

    for target in &targets {
        tracing::info!(target = %target, "sending hole-punch packets");
        for _ in 0..HOLE_PUNCH_REPEAT {
            let _ = socket.send_to(HOLE_PUNCH_PACKET, target).await;
            tokio::time::sleep(std::time::Duration::from_millis(10)).await;
        }
    }
    tokio::time::sleep(std::time::Duration::from_millis(200)).await;
}

fn remote_net_info_from_msg(msg: &ReqNewP2PCtrlAsServer) -> RemoteNetInfo {
    RemoteNetInfo {
        intranet_ip: msg.intranet_ip.clone(),
        intranet_port: msg.intranet_port,
        external_ip: msg.external_ip.clone(),
        external_port: msg.external_port,
    }
}

fn remote_net_info_from_client_msg(msg: &ReqNewP2PCtrlAsClient) -> RemoteNetInfo {
    RemoteNetInfo {
        intranet_ip: msg.intranet_ip.clone(),
        intranet_port: msg.intranet_port,
        external_ip: msg.external_ip.clone(),
        external_port: msg.external_port,
    }
}

/// P2P as **server** (KCP listener): punch hole, report our addr, then accept KCP connection.
///
/// Returns a yamux Connection that the caller should feed into `yamux_accept_loop`.
pub async fn make_p2p_session_as_server<S>(
    mut stream: S,
    msg: &ReqNewP2PCtrlAsServer,
    token: &TokenClaims,
) -> Result<Connection<tokio_util::compat::Compat<KcpStream>>>
where
    S: AsyncRead + AsyncWrite + Unpin + Send,
{
    let socket = UdpSocket::bind("0.0.0.0:0").await?;
    let local_addr = socket.local_addr()?;

    let external_addr = get_external_addr(&socket, token).await?;

    let peer_info = remote_net_info_from_msg(msg);
    send_hole_punch(&socket, &peer_info).await;

    let my_addr = Message::NetUDPAddr(NetUDPAddr {
        ip: external_addr.ip().to_string(),
        port: external_addr.port(),
        zone: String::new(),
    });
    protocol::write_msg(&mut stream, &my_addr).await?;
    drop(stream);

    drop(socket);
    tokio::time::sleep(std::time::Duration::from_secs(1)).await;

    tracing::info!(addr = %local_addr, "starting KCP listener for P2P");
    let mut kcp_listener = KcpListener::bind(kcp_config(), local_addr).await
        .map_err(|e| anyhow::anyhow!("KCP listen failed: {}", e))?;

    let (kcp_stream, peer) = tokio::time::timeout(
        std::time::Duration::from_secs(5),
        kcp_listener.accept(),
    )
    .await
    .map_err(|_| anyhow::anyhow!("KCP accept timed out"))?
    .map_err(|e| anyhow::anyhow!("KCP accept failed: {}", e))?;

    tracing::info!(peer = %peer, "KCP connection accepted");

    kcp_handshake_server(kcp_stream).await
}

/// P2P as **client** (KCP dial): report our addr, wait for OK, then connect KCP to peer.
pub async fn make_p2p_session_as_client<S>(
    mut stream: S,
    msg: &ReqNewP2PCtrlAsClient,
    token: &TokenClaims,
) -> Result<Connection<tokio_util::compat::Compat<KcpStream>>>
where
    S: AsyncRead + AsyncWrite + Unpin + Send,
{
    let socket = UdpSocket::bind("0.0.0.0:0").await?;

    let external_addr = get_external_addr(&socket, token).await?;

    let my_addr = Message::NetUDPAddr(NetUDPAddr {
        ip: external_addr.ip().to_string(),
        port: external_addr.port(),
        zone: String::new(),
    });
    protocol::write_msg(&mut stream, &my_addr).await?;

    let resp = tokio::time::timeout(
        std::time::Duration::from_secs(10),
        protocol::read_msg(&mut stream),
    )
    .await
    .map_err(|_| anyhow::anyhow!("timed out waiting for OK from server"))??;

    match resp {
        Message::OK(_) => {
            tracing::info!("received OK, proceeding with KCP connection");
        }
        other => {
            anyhow::bail!("expected OK message, got: {:?}", other);
        }
    }

    let peer_info = remote_net_info_from_client_msg(msg);
    send_hole_punch(&socket, &peer_info).await;

    let peer_addr: SocketAddr = format!("{}:{}", msg.external_ip, msg.external_port)
        .parse()
        .map_err(|e| anyhow::anyhow!("invalid peer addr: {}", e))?;

    tracing::info!(peer = %peer_addr, "connecting KCP to peer");
    let kcp_stream = KcpStream::connect_with_socket(&kcp_config(), socket, peer_addr)
        .await
        .map_err(|e| anyhow::anyhow!("KCP connect failed: {}", e))?;

    tokio::time::sleep(std::time::Duration::from_secs(1)).await;

    kcp_handshake_client(kcp_stream).await
}

/// Server-side KCP handshake: read Ping, reply Pong, then create yamux session.
async fn kcp_handshake_server(
    mut kcp_stream: KcpStream,
) -> Result<Connection<tokio_util::compat::Compat<KcpStream>>> {
    let msg = tokio::time::timeout(
        std::time::Duration::from_secs(5),
        protocol::read_msg(&mut kcp_stream),
    )
    .await
    .map_err(|_| anyhow::anyhow!("KCP handshake read timed out"))??;

    match msg {
        Message::Ping(_) => {
            tracing::info!("P2P KCP handshake: received Ping");
            let pong = Message::Pong(Pong {});
            protocol::write_msg(&mut kcp_stream, &pong).await?;
        }
        other => {
            anyhow::bail!("P2P KCP handshake: expected Ping, got {:?}", other);
        }
    }

    let connection = Connection::new(kcp_stream.compat(), Config::default(), Mode::Server);
    tracing::info!("P2P yamux session created (server side)");
    Ok(connection)
}

/// Client-side KCP handshake: send Ping, expect Pong, then create yamux session.
async fn kcp_handshake_client(
    mut kcp_stream: KcpStream,
) -> Result<Connection<tokio_util::compat::Compat<KcpStream>>> {
    let ping = Message::Ping(Ping {});
    protocol::write_msg(&mut kcp_stream, &ping).await?;

    let msg = tokio::time::timeout(
        std::time::Duration::from_secs(5),
        protocol::read_msg(&mut kcp_stream),
    )
    .await
    .map_err(|_| anyhow::anyhow!("KCP handshake: Pong timed out"))??;

    match msg {
        Message::Pong(_) => {
            tracing::info!("P2P KCP handshake: received Pong");
        }
        other => {
            anyhow::bail!("P2P KCP handshake: expected Pong, got {:?}", other);
        }
    }

    let connection = Connection::new(kcp_stream.compat(), Config::default(), Mode::Server);
    tracing::info!("P2P yamux session created (client side)");
    Ok(connection)
}
