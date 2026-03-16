use crate::chans;
use crate::models::{self, JsonResponse, Message};
use crate::netservice::handle;
use crate::protocol;
use std::sync::atomic::Ordering;
use tokio::io::AsyncWriteExt;
use tokio::net::{TcpListener, TcpStream};
use tokio_util::compat::TokioAsyncReadCompatExt;
use yamux::{Config, Connection, Mode};

pub async fn run_tasks() {
    chans::init_channels();
    tokio::spawn(ipv6_server_task());
    tokio::spawn(ipv6_client_task());
}

async fn ipv6_client_task() {
    while let Some(task) = chans::recv_client_task().await {
        tracing::info!("received IPv6 client task");

        let ip = &task.ipv6_addr_ip;
        let port = task.ipv6_addr_port;

        let addr: std::net::SocketAddr = match format!("[{}]:{}", ip, port).parse() {
            Ok(a) => a,
            Err(e) => {
                tracing::error!("invalid IPv6 address {}:{} - {}", ip, port, e);
                continue;
            }
        };

        let tcp = match TcpStream::connect(addr).await {
            Ok(conn) => conn,
            Err(e) => {
                tracing::error!("IPv6 connect failed: {}", e);
                continue;
            }
        };

        tracing::info!("IPv6 connected: {}", ip);

        let cred_msg = Message::JsonResponse(JsonResponse {
            code: 0,
            msg: String::new(),
            result: String::new(),
        });

        // Write credentials then continue with the stream
        let (read_half, write_half) = tcp.into_split();
        let mut writer = tokio::io::BufWriter::new(write_half);
        if let Err(e) = protocol::write_msg(&mut writer, &cred_msg).await {
            tracing::error!("IPv6 write credentials failed: {}", e);
            continue;
        }
        if let Err(e) = writer.flush().await {
            tracing::error!("IPv6 flush failed: {}", e);
            continue;
        }
        let write_half = writer.into_inner();
        let tcp = read_half.reunite(write_half).unwrap();

        let connection = Connection::new(tcp.compat(), Config::default(), Mode::Server);

        tracing::info!("IPv6 P2P client session created");
        tokio::spawn(async move {
            handle::handle_yamux_session(connection, String::new()).await;
        });
    }
}

async fn ipv6_server_task() {
    let listener = match TcpListener::bind("[::]:0").await {
        Ok(l) => l,
        Err(e) => {
            tracing::error!("IPv6 server listen failed: {}", e);
            return;
        }
    };

    let port = match listener.local_addr() {
        Ok(addr) => addr.port(),
        Err(e) => {
            tracing::error!("get IPv6 listener port failed: {}", e);
            return;
        }
    };

    tracing::info!("IPv6 server listening on port {}", port);
    crate::IPV6_LISTEN_PORT.store(port, Ordering::Relaxed);

    loop {
        match listener.accept().await {
            Ok((conn, addr)) => {
                tracing::info!("IPv6 server accepted connection from {}", addr);
                tokio::spawn(ipv6_client_handle(conn));
            }
            Err(e) => {
                tracing::debug!("IPv6 accept failed: {}", e);
                tokio::time::sleep(std::time::Duration::from_millis(100)).await;
            }
        }
    }
}

async fn ipv6_client_handle(tcp: TcpStream) {
    let (read_half, write_half) = tcp.into_split();
    let mut reader = tokio::io::BufReader::new(read_half);
    let token_str = match protocol::read_msg(&mut reader).await {
        Ok(raw_msg) => {
            extract_token_from_msg(&raw_msg)
        }
        Err(e) => {
            tracing::error!("IPv6 read message failed: {}", e);
            return;
        }
    };

    if let Some(ref t) = token_str {
        if let Err(e) = models::decode_unverified_token(t) {
            tracing::warn!("IPv6 invalid token: {}", e);
        }
    }

    let read_half = reader.into_inner();
    let tcp = read_half.reunite(write_half).unwrap();

    let connection = Connection::new(tcp.compat(), Config::default(), Mode::Server);

    tracing::info!("IPv6 server session created");
    handle::handle_yamux_session(connection, token_str.unwrap_or_default()).await;
}

fn extract_token_from_msg(msg: &Message) -> Option<String> {
    match msg {
        Message::JsonResponse(r) => {
            if !r.result.is_empty() {
                Some(r.result.clone())
            } else {
                None
            }
        }
        Message::GatewayLogin(l) => Some(l.token.clone()),
        Message::GatewayWorkConn(w) => Some(w.secret.clone()),
        _ => None,
    }
}
