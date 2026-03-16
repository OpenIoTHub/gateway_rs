use crate::io_util;
use anyhow::Result;
use futures::{Sink, Stream, StreamExt};
use std::net::SocketAddr;
use std::pin::Pin;
use std::task::{Context, Poll};
use tokio::io::{AsyncRead, AsyncWrite, ReadBuf};
use tokio::net::{TcpStream, UdpSocket};
use tokio_tungstenite::tungstenite::protocol::Message as WsMessage;
use tokio_tungstenite::{MaybeTlsStream, WebSocketStream};

pub async fn join_tcp<S>(stream: S, ip: &str, port: u16) -> Result<()>
where
    S: AsyncRead + AsyncWrite + Unpin + Send + 'static,
{
    let addr = format!("{}:{}", ip, port);
    let tcp = tokio::time::timeout(
        std::time::Duration::from_secs(30),
        TcpStream::connect(&addr),
    )
    .await??;
    io_util::join(stream, tcp).await;
    Ok(())
}

pub async fn join_stcp<S>(stream: S, ip: &str, port: u16) -> Result<()>
where
    S: AsyncRead + AsyncWrite + Unpin + Send + 'static,
{
    let addr = format!("{}:{}", ip, port);
    let tcp = TcpStream::connect(&addr).await?;
    let connector = tokio_native_tls::TlsConnector::from(native_tls::TlsConnector::new()?);
    let tls_stream = connector.connect(ip, tcp).await?;
    io_util::join(stream, tls_stream).await;
    Ok(())
}

pub async fn join_udp<S>(stream: S, ip: &str, port: u16) -> Result<()>
where
    S: AsyncRead + AsyncWrite + Unpin + Send + 'static,
{
    let remote_addr: SocketAddr = format!("{}:{}", ip, port).parse()?;
    let local_addr: SocketAddr = if remote_addr.is_ipv4() {
        "0.0.0.0:0".parse()?
    } else {
        "[::]:0".parse()?
    };
    let socket = UdpSocket::bind(local_addr).await?;
    socket.connect(remote_addr).await?;

    let (mut stream_read, mut stream_write) = tokio::io::split(stream);

    let sock_send = std::sync::Arc::new(socket);
    let sock_recv = sock_send.clone();

    let send_task = tokio::spawn(async move {
        let mut buf = vec![0u8; 65536];
        loop {
            let n = match tokio::io::AsyncReadExt::read(&mut stream_read, &mut buf).await {
                Ok(0) | Err(_) => break,
                Ok(n) => n,
            };
            if sock_send.send(&buf[..n]).await.is_err() {
                break;
            }
        }
    });

    let recv_task = tokio::spawn(async move {
        let mut buf = vec![0u8; 65536];
        loop {
            let n = match sock_recv.recv(&mut buf).await {
                Ok(0) | Err(_) => break,
                Ok(n) => n,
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
        _ = send_task => {},
        _ = recv_task => {},
    }
    Ok(())
}

pub async fn join_ws<S>(stream: S, url: &str, _protocol: &str, _origin: &str) -> Result<()>
where
    S: AsyncRead + AsyncWrite + Unpin + Send + 'static,
{
    let (ws_stream, _) = tokio_tungstenite::connect_async(url).await?;
    let ws_compat = WsCompat::new(ws_stream);
    io_util::join(stream, ws_compat).await;
    Ok(())
}

pub async fn join_wss<S>(stream: S, url: &str, _protocol: &str, _origin: &str) -> Result<()>
where
    S: AsyncRead + AsyncWrite + Unpin + Send + 'static,
{
    let connector = tokio_tungstenite::Connector::NativeTls(native_tls::TlsConnector::new()?);
    let (ws_stream, _) =
        tokio_tungstenite::connect_async_tls_with_config(url, None, false, Some(connector)).await?;
    let ws_compat = WsCompat::new(ws_stream);
    io_util::join(stream, ws_compat).await;
    Ok(())
}

#[cfg(feature = "ssh")]
pub async fn join_ssh<S>(
    stream: S,
    ip: &str,
    port: u16,
    username: &str,
    password: &str,
) -> Result<()>
where
    S: AsyncRead + AsyncWrite + Unpin + Send + 'static,
{
    use russh::client;
    use russh::keys::ssh_key;
    use std::sync::Arc;

    struct SshHandler;

    impl client::Handler for SshHandler {
        type Error = anyhow::Error;

        async fn check_server_key(
            &mut self,
            _server_public_key: &ssh_key::PublicKey,
        ) -> std::result::Result<bool, Self::Error> {
            Ok(true)
        }
    }

    let config = Arc::new(client::Config::default());
    let addr = (ip.to_string(), port);
    let mut session = client::connect(config, addr, SshHandler).await?;

    let auth_result = session.authenticate_password(username, password).await?;
    if !auth_result.success() {
        anyhow::bail!("SSH authentication failed for user {}", username);
    }

    let channel = session.channel_open_session().await?;
    channel
        .request_pty(false, "xterm", 80, 25, 0, 0, &[])
        .await?;
    channel.request_shell(false).await?;

    let (mut stream_read, mut stream_write) = tokio::io::split(stream);
    let channel_stream = channel.into_stream();
    let (mut ch_read, mut ch_write) = tokio::io::split(channel_stream);

    let to_ssh = tokio::spawn(async move {
        let _ = tokio::io::copy(&mut stream_read, &mut ch_write).await;
    });
    let from_ssh = tokio::spawn(async move {
        let _ = tokio::io::copy(&mut ch_read, &mut stream_write).await;
    });

    tokio::select! {
        _ = to_ssh => {},
        _ = from_ssh => {},
    }
    Ok(())
}

#[cfg(not(feature = "ssh"))]
pub async fn join_ssh<S>(
    stream: S,
    ip: &str,
    port: u16,
    _username: &str,
    _password: &str,
) -> Result<()>
where
    S: AsyncRead + AsyncWrite + Unpin + Send + 'static,
{
    let addr = format!("{}:{}", ip, port);
    let tcp = TcpStream::connect(&addr).await?;
    io_util::join(stream, tcp).await;
    Ok(())
}

#[cfg(feature = "serial")]
pub async fn join_serial_port<S>(stream: S, opts: &crate::models::ConnectSerialPort) -> Result<()>
where
    S: AsyncRead + AsyncWrite + Unpin + Send + 'static,
{
    use tokio_serial::{DataBits, Parity, StopBits};

    let data_bits = match opts.data_bits {
        5 => DataBits::Five,
        6 => DataBits::Six,
        7 => DataBits::Seven,
        _ => DataBits::Eight,
    };
    let stop_bits = match opts.stop_bits {
        2 => StopBits::Two,
        _ => StopBits::One,
    };
    let parity = match opts.parity_mode {
        1 => Parity::Odd,
        2 => Parity::Even,
        _ => Parity::None,
    };

    let builder = tokio_serial::new(&opts.port_name, opts.baud_rate)
        .data_bits(data_bits)
        .stop_bits(stop_bits)
        .parity(parity);
    let serial = tokio_serial::SerialStream::open(&builder)?;
    io_util::join(stream, serial).await;
    Ok(())
}

#[cfg(not(feature = "serial"))]
pub async fn join_serial_port<S>(
    _stream: S,
    _opts: &crate::models::ConnectSerialPort,
) -> Result<()>
where
    S: AsyncRead + AsyncWrite + Unpin + Send + 'static,
{
    anyhow::bail!("serial port support not compiled (enable 'serial' feature)")
}

// WebSocket <-> AsyncRead+AsyncWrite adapter
use futures::stream::{SplitSink, SplitStream};

struct WsCompat {
    read_buf: Vec<u8>,
    read_pos: usize,
    sink: SplitSink<WebSocketStream<MaybeTlsStream<TcpStream>>, WsMessage>,
    stream: SplitStream<WebSocketStream<MaybeTlsStream<TcpStream>>>,
}

impl WsCompat {
    fn new(ws: WebSocketStream<MaybeTlsStream<TcpStream>>) -> Self {
        let (sink, stream) = ws.split();
        Self {
            read_buf: Vec::new(),
            read_pos: 0,
            sink,
            stream,
        }
    }
}

impl AsyncRead for WsCompat {
    fn poll_read(
        mut self: Pin<&mut Self>,
        cx: &mut Context<'_>,
        buf: &mut ReadBuf<'_>,
    ) -> Poll<std::io::Result<()>> {
        if self.read_pos < self.read_buf.len() {
            let remaining = &self.read_buf[self.read_pos..];
            let to_copy = remaining.len().min(buf.remaining());
            buf.put_slice(&remaining[..to_copy]);
            self.read_pos += to_copy;
            if self.read_pos >= self.read_buf.len() {
                self.read_buf.clear();
                self.read_pos = 0;
            }
            return Poll::Ready(Ok(()));
        }

        let this = &mut *self;
        match Pin::new(&mut this.stream).poll_next(cx) {
            Poll::Ready(Some(Ok(WsMessage::Binary(data)))) => {
                let to_copy = data.len().min(buf.remaining());
                buf.put_slice(&data[..to_copy]);
                if to_copy < data.len() {
                    this.read_buf = data[to_copy..].to_vec();
                    this.read_pos = 0;
                }
                Poll::Ready(Ok(()))
            }
            Poll::Ready(Some(Ok(WsMessage::Text(text)))) => {
                let data = text.as_bytes();
                let to_copy = data.len().min(buf.remaining());
                buf.put_slice(&data[..to_copy]);
                if to_copy < data.len() {
                    this.read_buf = data[to_copy..].to_vec();
                    this.read_pos = 0;
                }
                Poll::Ready(Ok(()))
            }
            Poll::Ready(Some(Ok(_))) => {
                cx.waker().wake_by_ref();
                Poll::Pending
            }
            Poll::Ready(Some(Err(e))) => Poll::Ready(Err(std::io::Error::other(e))),
            Poll::Ready(None) => Poll::Ready(Ok(())),
            Poll::Pending => Poll::Pending,
        }
    }
}

impl AsyncWrite for WsCompat {
    fn poll_write(
        mut self: Pin<&mut Self>,
        cx: &mut Context<'_>,
        buf: &[u8],
    ) -> Poll<std::io::Result<usize>> {
        let this = &mut *self;
        match <SplitSink<WebSocketStream<MaybeTlsStream<TcpStream>>, WsMessage> as Sink<WsMessage>>::poll_ready(Pin::new(&mut this.sink), cx) {
            Poll::Ready(Ok(())) => {
                let msg = WsMessage::Binary(buf.to_vec().into());
                match <SplitSink<WebSocketStream<MaybeTlsStream<TcpStream>>, WsMessage> as Sink<WsMessage>>::start_send(Pin::new(&mut this.sink), msg) {
                    Ok(()) => Poll::Ready(Ok(buf.len())),
                    Err(e) => Poll::Ready(Err(std::io::Error::other(e))),
                }
            }
            Poll::Ready(Err(e)) => Poll::Ready(Err(std::io::Error::other(e))),
            Poll::Pending => Poll::Pending,
        }
    }

    fn poll_flush(
        mut self: Pin<&mut Self>,
        cx: &mut Context<'_>,
    ) -> Poll<std::io::Result<()>> {
        let this = &mut *self;
        match <SplitSink<WebSocketStream<MaybeTlsStream<TcpStream>>, WsMessage> as Sink<WsMessage>>::poll_flush(Pin::new(&mut this.sink), cx) {
            Poll::Ready(Ok(())) => Poll::Ready(Ok(())),
            Poll::Ready(Err(e)) => Poll::Ready(Err(std::io::Error::other(e))),
            Poll::Pending => Poll::Pending,
        }
    }

    fn poll_shutdown(
        mut self: Pin<&mut Self>,
        cx: &mut Context<'_>,
    ) -> Poll<std::io::Result<()>> {
        let this = &mut *self;
        match <SplitSink<WebSocketStream<MaybeTlsStream<TcpStream>>, WsMessage> as Sink<WsMessage>>::poll_close(Pin::new(&mut this.sink), cx) {
            Poll::Ready(Ok(())) => Poll::Ready(Ok(())),
            Poll::Ready(Err(e)) => Poll::Ready(Err(std::io::Error::other(e))),
            Poll::Pending => Poll::Pending,
        }
    }
}
