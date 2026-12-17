use std::io;
use std::io::Read;
use std::time::{SystemTime, UNIX_EPOCH};

use rustcraft_common::{
    append_string, append_varint, decode_varint, read_packet, write_packet, PROTOCOL_1_9_1,
};
use tokio::net::TcpStream;

#[tokio::main]
async fn main() -> io::Result<()> {
    let mut args = std::env::args();
    let _program = args.next();
    match args.next().as_deref() {
        Some("status") => {
            let host = args.next().unwrap_or_else(|| "127.0.0.1".to_string());
            let port = args
                .next()
                .and_then(|value| value.parse().ok())
                .unwrap_or(25565);
            query_status(&host, port).await
        }
        _ => {
            println!("Usage: rustcraft-client status <host> <port>");
            Ok(())
        }
    }
}

async fn query_status(host: &str, port: u16) -> io::Result<()> {
    let mut stream = TcpStream::connect((host, port)).await?;

    let mut handshake = vec![0x00];
    append_varint(&mut handshake, PROTOCOL_1_9_1);
    append_string(&mut handshake, host);
    handshake.extend_from_slice(&port.to_be_bytes());
    append_varint(&mut handshake, 1);
    write_packet(&mut stream, &handshake).await?;

    write_packet(&mut stream, &[0x00]).await?;
    let response = read_packet(&mut stream).await?;
    let mut cursor = std::io::Cursor::new(response);
    if decode_varint(&mut cursor)? != 0x00 {
        return Err(io::Error::new(
            io::ErrorKind::InvalidData,
            "expected status response",
        ));
    }
    let length = decode_varint(&mut cursor)? as usize;
    let mut json = vec![0u8; length];
    cursor.read_exact(&mut json)?;
    println!("{}", String::from_utf8_lossy(&json));

    let payload = SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .unwrap_or_default()
        .as_millis() as i64;
    let mut ping = vec![0x01];
    ping.extend_from_slice(&payload.to_be_bytes());
    write_packet(&mut stream, &ping).await?;
    let pong = read_packet(&mut stream).await?;
    let mut cursor = std::io::Cursor::new(pong);
    if decode_varint(&mut cursor)? != 0x01 {
        return Err(io::Error::new(
            io::ErrorKind::InvalidData,
            "expected pong packet",
        ));
    }
    println!("Ping/pong successful");
    Ok(())
}
