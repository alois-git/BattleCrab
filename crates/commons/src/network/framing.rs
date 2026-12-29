//! Reads and writes packets. Each starts with its length in 2 bytes, lowest byte first. The
//! length includes these 2 bytes.

use tokio::io::{AsyncRead, AsyncReadExt, AsyncWrite, AsyncWriteExt};

pub const HEADER_SIZE: usize = 2;

/// Reads one frame; returns the payload (without header), or `None` on a
/// clean EOF before the header. Oversized/undersized frames are IO errors.
pub async fn read_frame<R: AsyncRead + Unpin>(
    read: &mut R,
    max_payload: usize,
) -> std::io::Result<Option<Vec<u8>>> {
    let mut header = [0u8; HEADER_SIZE];
    match read.read_exact(&mut header).await {
        Ok(_) => {}
        Err(e) if e.kind() == std::io::ErrorKind::UnexpectedEof => return Ok(None),
        Err(e) => return Err(e),
    }
    let total = u16::from_le_bytes(header) as usize;
    if total < HEADER_SIZE || total - HEADER_SIZE > max_payload {
        return Err(std::io::Error::new(
            std::io::ErrorKind::InvalidData,
            format!("bad frame length {total}"),
        ));
    }
    let mut payload = vec![0u8; total - HEADER_SIZE];
    read.read_exact(&mut payload).await?;
    Ok(Some(payload))
}

/// Appends one packet to `buf`: a header with the payload length + 2 (little-endian), then
/// the payload.
///
/// To send several packets, frame them all into one buffer and write it once. The sockets
/// use `TCP_NODELAY`, so every separate write leaves as its own small segment.
pub fn frame_into(buf: &mut Vec<u8>, payload: &[u8]) {
    let total = (payload.len() + HEADER_SIZE) as u16;
    buf.extend_from_slice(&total.to_le_bytes());
    buf.extend_from_slice(payload);
}

/// Writes one packet, header and payload together in one write. To send several packets at
/// once, use [`frame_into`].
pub async fn write_frame<W: AsyncWrite + Unpin>(
    write: &mut W,
    payload: &[u8],
) -> std::io::Result<()> {
    let mut buf = Vec::with_capacity(payload.len() + HEADER_SIZE);
    frame_into(&mut buf, payload);
    write.write_all(&buf).await?;
    write.flush().await
}
