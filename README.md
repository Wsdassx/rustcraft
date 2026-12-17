# rustcraft

A Minecraft-compatible voxel project written in Rust.

This workspace provides a protocol foundation for Minecraft Java Edition 1.9.1
(protocol 109): length-prefixed packets, VarInts, a status server, and a CLI
status client.

## Run the server

```bash
cargo run -p rustcraft-server
```

The server listens on `127.0.0.1:25565` by default. Configure it with
`RUSTCRAFT_HOST` and `RUSTCRAFT_PORT`.

## Query the server

```bash
cargo run -p rustcraft-client -- status 127.0.0.1 25565
```
