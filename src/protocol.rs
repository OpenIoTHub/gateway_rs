use crate::models::Message;
use anyhow::Result;
use tokio::io::{AsyncRead, AsyncReadExt, AsyncWrite, AsyncWriteExt};

const MAX_MSG_SIZE: u32 = 8 * 1024 * 1024; // 8MB

async fn read_frame<R: AsyncRead + Unpin>(reader: &mut R) -> Result<Vec<u8>> {
    let mut len_buf = [0u8; 4];
    reader.read_exact(&mut len_buf).await?;
    let length = u32::from_be_bytes(len_buf);
    if length > MAX_MSG_SIZE {
        anyhow::bail!("message too large: {} bytes", length);
    }
    if length == 0 {
        return Ok(Vec::new());
    }
    let mut buf = vec![0u8; length as usize];
    reader.read_exact(&mut buf).await?;
    Ok(buf)
}

async fn write_frame<W: AsyncWrite + Unpin>(writer: &mut W, data: &[u8]) -> Result<()> {
    let len = data.len() as u32;
    writer.write_all(&len.to_be_bytes()).await?;
    writer.write_all(data).await?;
    Ok(())
}

pub async fn read_msg<R: AsyncRead + Unpin>(reader: &mut R) -> Result<Message> {
    let type_bytes = read_frame(reader).await?;
    let type_str = std::str::from_utf8(&type_bytes)?;
    let json_bytes = read_frame(reader).await?;
    Message::from_type_and_json(type_str, &json_bytes)
}

pub async fn write_msg<W: AsyncWrite + Unpin>(writer: &mut W, msg: &Message) -> Result<()> {
    let type_str = msg.type_string();
    let json_bytes = msg.to_json()?;
    write_frame(writer, type_str.as_bytes()).await?;
    write_frame(writer, &json_bytes).await?;
    writer.flush().await?;
    Ok(())
}
