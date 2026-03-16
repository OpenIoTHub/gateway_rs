use crate::config;
use crate::models::*;
#[cfg(feature = "p2p")]
use crate::netservice::p2p;
use crate::netservice::{conn, login, service};
use crate::protocol;
use crate::services::gateway_manager::get_gateway_manager;
use anyhow::Result;
use std::future::Future;
use std::pin::Pin;
use tokio::io::{AsyncRead, AsyncWrite};
use tokio_util::compat::{FuturesAsyncReadCompatExt, TokioAsyncReadCompatExt};
use yamux::{Config, Connection, Mode};

pub trait AsyncStream: AsyncRead + AsyncWrite + Unpin + Send {}
impl<T: AsyncRead + AsyncWrite + Unpin + Send> AsyncStream for T {}

pub fn handle_stream_boxed(
    mut stream: Box<dyn AsyncStream>,
    token_str: String,
) -> Pin<Box<dyn Future<Output = ()> + Send>> {
    Box::pin(async move {
    let result: Result<()> = async {
        let _token_model = if !token_str.is_empty() {
            decode_unverified_token(&token_str).ok()
        } else {
            None
        };

        let raw_msg = protocol::read_msg(&mut stream).await?;

        match raw_msg {
            Message::ConnectTCP(m) => {
                tracing::info!("TCP connection: {}:{}", m.target_ip, m.target_port);
                conn::join_tcp(stream, &m.target_ip, m.target_port).await?;
            }
            Message::ConnectSTCP(m) => {
                tracing::info!("STCP connection: {}:{}", m.target_ip, m.target_port);
                conn::join_stcp(stream, &m.target_ip, m.target_port).await?;
            }
            Message::ConnectUDP(m) => {
                tracing::info!("UDP connection: {}:{}", m.target_ip, m.target_port);
                conn::join_udp(stream, &m.target_ip, m.target_port).await?;
            }
            Message::ConnectSerialPort(m) => {
                tracing::info!("Serial port: {} @ {}bps ({}-{}-{})",
                    m.port_name, m.baud_rate, m.data_bits, m.stop_bits, m.parity_mode);
                conn::join_serial_port(stream, &m).await?;
            }
            Message::ConnectWs(m) => {
                tracing::info!("WebSocket connection: {}", m.target_url);
                conn::join_ws(stream, &m.target_url, &m.protocol, &m.origin).await?;
            }
            Message::ConnectWss(m) => {
                tracing::info!("WebSocket Secure connection: {}", m.target_url);
                conn::join_wss(stream, &m.target_url, &m.protocol, &m.origin).await?;
            }
            Message::ConnectSSH(m) => {
                tracing::info!("SSH connection: {}:{}", m.target_ip, m.target_port);
                conn::join_ssh(stream, &m.target_ip, m.target_port, &m.user_name, &m.pass_word)
                    .await?;
            }
            Message::NewService(m) => {
                service::service_hdl(stream, &m).await?;
            }
            Message::NewSubSession(_) => {
                tracing::info!("new sub session");
                let compat = stream.compat();
                let mut connection = Connection::new(compat, Config::default(), Mode::Server);
                yamux_accept_loop(&mut connection, &token_str).await;
            }
            Message::RequestNewWorkConn(_) => {
                tracing::info!("server requests a new work connection");
                drop(stream);
                new_work_conn(token_str).await;
            }
            Message::Ping(_) => {
                let pong = Message::Pong(Pong {});
                protocol::write_msg(&mut stream, &pong).await?;
            }
            Message::ReqNewP2PCtrlAsServer(m) => {
                #[cfg(feature = "p2p")]
                {
                    tracing::info!("P2P as server: peer {}:{}", m.external_ip, m.external_port);
                    let token_model = _token_model.clone();
                    let token = token_str.clone();
                    tokio::spawn(async move {
                        let Some(tm) = token_model else {
                            tracing::warn!("P2P as server: token not available");
                            return;
                        };
                        match p2p::make_p2p_session_as_server(stream, &m, &tm).await {
                            Ok(mut connection) => {
                                yamux_accept_loop(&mut connection, &token).await;
                            }
                            Err(e) => {
                                tracing::error!("P2P server session failed: {}", e);
                            }
                        }
                    });
                    return Ok(());
                }
                #[cfg(not(feature = "p2p"))]
                {
                    let _ = m;
                    tracing::warn!("P2P not compiled (enable 'p2p' feature)");
                }
            }
            Message::ReqNewP2PCtrlAsClient(m) => {
                #[cfg(feature = "p2p")]
                {
                    tracing::info!("P2P as client: peer {}:{}", m.external_ip, m.external_port);
                    let token_model = _token_model.clone();
                    let token = token_str.clone();
                    tokio::spawn(async move {
                        let Some(tm) = token_model else {
                            tracing::warn!("P2P as client: token not available");
                            return;
                        };
                        match p2p::make_p2p_session_as_client(stream, &m, &tm).await {
                            Ok(mut connection) => {
                                yamux_accept_loop(&mut connection, &token).await;
                            }
                            Err(e) => {
                                tracing::error!("P2P client session failed: {}", e);
                            }
                        }
                    });
                    return Ok(());
                }
                #[cfg(not(feature = "p2p"))]
                {
                    let _ = m;
                    tracing::warn!("P2P not compiled (enable 'p2p' feature)");
                }
            }
            Message::CheckStatusRequest(m) => {
                let (code, message) = match m.r#type.as_str() {
                    "tcp" | "udp" | "tls" => {
                        service::check_tcp_udp_tls_async(&m.r#type, &m.addr).await
                    }
                    _ => (1, "type not support".to_string()),
                };
                let resp = Message::CheckStatusResponse(CheckStatusResponse { code, message });
                protocol::write_msg(&mut stream, &resp).await?;
            }
            Message::DeleteGatewayJwt(_) => {
                drop(stream);
                if let Some(ref tm) = _token_model {
                    let run_id = tm.run_id.clone();
                    tokio::spawn(async move {
                        if let Err(e) = get_gateway_manager().del_server(&run_id).await {
                            tracing::warn!("del server on DeleteGatewayJwt: {}", e);
                        }
                        {
                            let mut cfg = config::get_config().write().await;
                            cfg.loginwithtokenmap.remove(&run_id);
                        }
                        if let Err(e) = config::save_config().await {
                            tracing::error!("save config after DeleteGatewayJwt: {}", e);
                        }
                        tracing::info!("gateway jwt deleted for runId: {}", run_id);
                    });
                }
            }
            other => {
                tracing::warn!("unknown message type: {:?}", other);
            }
        }
        Ok(())
    }
    .await;

    if let Err(e) = result {
        tracing::debug!("handle stream error: {}", e);
    }
    }) // close Box::pin(async move {
}

async fn yamux_accept_loop<T>(connection: &mut Connection<T>, token_str: &str)
where
    T: futures::AsyncRead + futures::AsyncWrite + Unpin,
{
    loop {
        let s = std::future::poll_fn(|cx| connection.poll_next_inbound(cx)).await;
        match s {
            Some(Ok(yamux_stream)) => {
                let token = token_str.to_string();
                let boxed: Box<dyn AsyncStream> = Box::new(yamux_stream.compat());
                tokio::spawn(handle_stream_boxed(boxed, token));
            }
            Some(Err(e)) => {
                tracing::debug!("yamux session error: {}", e);
                break;
            }
            None => break,
        }
    }
}

pub async fn handle_yamux_session(
    mut connection: Connection<tokio_util::compat::Compat<tokio::net::TcpStream>>,
    token_str: String,
) {
    yamux_accept_loop(&mut connection, &token_str).await;
}

async fn new_work_conn(token_str: String) {
    if token_str.is_empty() {
        tracing::warn!("token is empty, cannot create work connection");
        return;
    }
    match login::login_work_conn(&token_str).await {
        Ok(conn) => {
            tracing::info!("work connection created successfully");
            let boxed: Box<dyn AsyncStream> = Box::new(conn);
            handle_stream_boxed(boxed, token_str).await;
        }
        Err(e) => {
            tracing::error!("failed to create work connection: {}", e);
        }
    }
}
