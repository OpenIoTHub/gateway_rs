use tokio::io::{AsyncRead, AsyncWrite};

pub async fn join<A, B>(mut a: A, mut b: B)
where
    A: AsyncRead + AsyncWrite + Unpin,
    B: AsyncRead + AsyncWrite + Unpin,
{
    let result = tokio::io::copy_bidirectional(&mut a, &mut b).await;
    if let Err(e) = result {
        tracing::debug!("bidirectional copy ended: {}", e);
    }
}
