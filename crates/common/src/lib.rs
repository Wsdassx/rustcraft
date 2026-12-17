use std::io;

use tokio::io::{AsyncRead, AsyncReadExt, AsyncWrite, AsyncWriteExt};

pub const PROTOCOL_1_9_1: i32 = 109;

pub fn encode_varint(value: i32) -> Vec<u8> {
    let mut value = value as u32;
    let mut encoded = Vec::new();
    loop {
        let mut byte = (value & 0x7f) as u8;
        value >>= 7;
        if value != 0 {
            byte |= 0x80;
        }
        encoded.push(byte);
        if value == 0 {
            return encoded;
        }
    }
}

pub fn decode_varint<R: io::Read>(reader: &mut R) -> io::Result<i32> {
    let mut result = 0u32;
    for i in 0..5 {
        let mut byte = [0u8; 1];
        reader.read_exact(&mut byte)?;
        result |= ((byte[0] & 0x7f) as u32) << (7 * i);
        if byte[0] & 0x80 == 0 {
            return Ok(result as i32);
        }
    }
    Err(io::Error::new(
        io::ErrorKind::InvalidData,
        "VarInt is too long",
    ))
}

pub async fn read_varint<R: AsyncRead + Unpin>(reader: &mut R) -> io::Result<i32> {
    let mut result = 0u32;
    for i in 0..5 {
        let mut byte = [0u8; 1];
        reader.read_exact(&mut byte).await?;
        result |= ((byte[0] & 0x7f) as u32) << (7 * i);
        if byte[0] & 0x80 == 0 {
            return Ok(result as i32);
        }
    }
    Err(io::Error::new(
        io::ErrorKind::InvalidData,
        "VarInt is too long",
    ))
}

pub async fn read_packet<R: AsyncRead + Unpin>(reader: &mut R) -> io::Result<Vec<u8>> {
    let length = read_varint(reader).await?;
    if !(0..=2 * 1024 * 1024).contains(&length) {
        return Err(io::Error::new(
            io::ErrorKind::InvalidData,
            "packet length is out of range",
        ));
    }
    let mut payload = vec![0u8; length as usize];
    reader.read_exact(&mut payload).await?;
    Ok(payload)
}

pub async fn write_packet<W: AsyncWrite + Unpin>(writer: &mut W, payload: &[u8]) -> io::Result<()> {
    writer
        .write_all(&encode_varint(payload.len() as i32))
        .await?;
    writer.write_all(payload).await?;
    writer.flush().await?;
    Ok(())
}

pub fn append_varint(buffer: &mut Vec<u8>, value: i32) {
    buffer.extend_from_slice(&encode_varint(value));
}

pub fn append_string(buffer: &mut Vec<u8>, value: &str) {
    append_varint(buffer, value.len() as i32);
    buffer.extend_from_slice(value.as_bytes());
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn varint_round_trip() {
        for value in [0, 1, 127, 128, 255, 109, -1, i32::MIN, i32::MAX] {
            let bytes = encode_varint(value);
            let mut cursor = std::io::Cursor::new(bytes);
            assert_eq!(decode_varint(&mut cursor).unwrap(), value);
        }
    }
}
