use std::env;
use std::io::{self, Read};

use rustcraft_common::{append_string, decode_varint, read_packet, write_packet, PROTOCOL_1_9_1};
use tokio::net::{TcpListener, TcpStream};
use tracing::{info, warn};

#[tokio::main]
async fn main() -> io::Result<()> {
    tracing_subscriber::fmt()
        .with_env_filter(
            env::var("RUSTCRAFT_LOG").unwrap_or_else(|_| "rustcraft_server=info".to_string()),
        )
        .init();

    let host = env::var("RUSTCRAFT_HOST").unwrap_or_else(|_| "127.0.0.1".to_string());
    let port = env::var("RUSTCRAFT_PORT")
        .ok()
        .and_then(|value| value.parse().ok())
        .unwrap_or(25565);
    let listener = TcpListener::bind((host.as_str(), port)).await?;
    info!(
        "Minecraft 1.9.1 status server listening on {}:{}",
        host, port
    );

    loop {
        let (stream, address) = listener.accept().await?;
        tokio::spawn(async move {
            if let Err(error) = handle_connection(stream).await {
                warn!(%address, "connection ended: {error}");
            }
        });
    }
}

async fn handle_connection(mut stream: TcpStream) -> io::Result<()> {
    let handshake = read_packet(&mut stream).await?;
    let mut cursor = std::io::Cursor::new(handshake);
    let packet_id = decode_varint(&mut cursor)?;
    if packet_id != 0x00 {
        return Err(io::Error::new(
            io::ErrorKind::InvalidData,
            "expected handshake packet",
        ));
    }

    let protocol = decode_varint(&mut cursor)?;
    let host_length = decode_varint(&mut cursor)? as usize;
    let mut host = vec![0u8; host_length];
    cursor.read_exact(&mut host)?;
    let mut port = [0u8; 2];
    cursor.read_exact(&mut port)?;
    let next_state = decode_varint(&mut cursor)?;

    if protocol != PROTOCOL_1_9_1 {
        info!("handshake from unsupported protocol {protocol}");
    }

    match next_state {
        1 => handle_status(stream).await,
        2 => handle_login(stream).await,
        _ => Err(io::Error::new(
            io::ErrorKind::InvalidData,
            format!("unknown handshake next state: {next_state}"),
        )),
    }
}

async fn handle_status(mut stream: TcpStream) -> io::Result<()> {
    let request = read_packet(&mut stream).await?;
    let mut cursor = std::io::Cursor::new(request);
    if decode_varint(&mut cursor)? != 0x00 {
        return Err(io::Error::new(
            io::ErrorKind::InvalidData,
            "expected status request",
        ));
    }

    let status = serde_json::json!({
        "version": {
            "name": "1.9.1",
            "protocol": PROTOCOL_1_9_1
        },
        "players": {
            "max": 20,
            "online": 0,
            "sample": []
        },
        "description": {
            "text": "Rustcraft server"
        }
    });

    let mut response = vec![0x00];
    append_string(&mut response, &status.to_string());
    write_packet(&mut stream, &response).await?;

    let ping = read_packet(&mut stream).await?;
    let mut cursor = std::io::Cursor::new(ping);
    if decode_varint(&mut cursor)? != 0x01 {
        return Err(io::Error::new(
            io::ErrorKind::InvalidData,
            "expected ping packet",
        ));
    }
    let mut payload = [0u8; 8];
    cursor.read_exact(&mut payload)?;

    let mut pong = vec![0x01];
    pong.extend_from_slice(&payload);
    write_packet(&mut stream, &pong).await
}

async fn handle_login(mut stream: TcpStream) -> io::Result<()> {
    let message = serde_json::json!({
        "text": "Rustcraft is running, but world and login gameplay are not implemented yet."
    })
    .to_string();
    let mut packet = vec![0x00];
    append_string(&mut packet, &message);
    write_packet(&mut stream, &packet).await
}
