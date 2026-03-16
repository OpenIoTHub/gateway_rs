use crate::info;
use crate::models::{decode_unverified_token, GatewayLogin, GatewayWorkConn, Message};
use crate::protocol;
use anyhow::Result;
use tokio::io::AsyncWriteExt;
use tokio::net::TcpStream;
use tokio_util::compat::TokioAsyncReadCompatExt;
use yamux::{Config, Connection, Mode};

pub type YamuxConnection = Connection<tokio_util::compat::Compat<TcpStream>>;

pub async fn login_server(token_str: &str) -> Result<YamuxConnection> {
    let token = decode_unverified_token(token_str)?;
    let addr = format!("{}:{}", token.host, token.tcp_port);

    let tcp = tokio::time::timeout(
        std::time::Duration::from_secs(2),
        TcpStream::connect(&addr),
    )
    .await??;

    let login_msg = Message::GatewayLogin(GatewayLogin {
        token: token_str.to_string(),
        os: std::env::consts::OS.to_string(),
        arch: std::env::consts::ARCH.to_string(),
        version: info::VERSION.to_string(),
        disable_muxer: false,
    });

    // Write login message using split/reunite pattern
    let (read_half, write_half) = tcp.into_split();
    let mut writer = tokio::io::BufWriter::new(write_half);
    protocol::write_msg(&mut writer, &login_msg).await?;
    writer.flush().await?;
    let write_half = writer.into_inner();
    let tcp = read_half.reunite(write_half)?;

    let connection = Connection::new(tcp.compat(), Config::default(), Mode::Server);

    tracing::info!("login OK! server={}", addr);
    Ok(connection)
}

pub async fn login_work_conn(token_str: &str) -> Result<TcpStream> {
    let token = decode_unverified_token(token_str)?;
    let addr = format!("{}:{}", token.host, token.tcp_port);

    let tcp = TcpStream::connect(&addr).await?;

    let login_msg = Message::GatewayWorkConn(GatewayWorkConn {
        run_id: token.run_id,
        secret: token_str.to_string(),
        version: info::VERSION.to_string(),
    });

    let (read_half, write_half) = tcp.into_split();
    let mut writer = tokio::io::BufWriter::new(write_half);
    protocol::write_msg(&mut writer, &login_msg).await?;
    writer.flush().await?;
    let write_half = writer.into_inner();
    let tcp = read_half.reunite(write_half)?;

    Ok(tcp)
}
