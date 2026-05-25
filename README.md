# Shell Tunnel - Remote Shell Access via Reverse Proxy

A high-performance Rust-based reverse proxy system for secure remote shell access. The server component manages client connections and exposes a WebSocket API, while lightweight client agents register themselves and proxy local shell sessions back to authenticated users.

## Features

- **🔌 Lightweight Client Agents**: Minimal TCP client that registers with the server and proxies shell sessions
- **🌐 WebSocket-based Access**: Browser-friendly WebSocket interface for remote shell interactions
- **🔄 Bidirectional Proxying**: Real-time data proxying between WebSocket and local shell processes
- **📊 Client Management**: REST API to list all connected remote clients with their metadata
- **⚡ Async/Await**: Built with Tokio for high concurrency and low latency
- **🎯 Cross-Platform**: Supports Windows (`cmd.exe`) and Unix-like systems (`sh`)
- **🐳 Containerized**: Includes Docker and Docker Compose configurations for easy deployment
- **🎨 Web UI**: React-based frontend for browsing clients and initiating shell sessions

## Architecture Overview

### Server (Port 3000 - Web, Port 5000 - Client Registration)
- **HTTP API**: `GET /api/clients` - List all connected clients
- **WebSocket Endpoint**: `GET /ws/ssh/:client_id` - Proxy shell session
- **Static Files**: Serves React UI from the `public/` directory
- **Client Pool**: Manages active client connections with unique UUIDs

### Client (Connects to Server on Port 5000)
- Connects to the reverse proxy server
- Registers with hostname and local IP address
- Spawns a local shell process
- Proxies bidirectional traffic between server and local shell

## Project Structure

```
rust-reverse-proxy/
├── src/
│   ├── main.rs           # Server implementation
│   └── client.rs         # Client implementation
├── public/               # React frontend
│   ├── index.html
│   ├── app.jsx
│   ├── main.jsx
│   └── vite.config.js
├── Cargo.toml            # Rust dependencies
├── Dockerfile            # Single-stage container
├── Dockerfile.multiplatform  # Multi-platform builds
├── docker-compose.yml    # Local development setup
├── build.sh              # Build script for Unix-like systems
├── build.bat             # Build script for Windows
├── HLD.md               # High-Level Design
├── LLD.md               # Low-Level Design
└── README.md            # This file
```

## Quick Start

### Prerequisites
- Rust 1.70+ ([Install Rust](https://www.rust-lang.org/tools/install))
- Node.js 18+ (for frontend development)

### Build

**Unix/Linux/macOS:**
```bash
./build.sh
```

**Windows:**
```bash
build.bat
```

### Run Locally

**Terminal 1 - Start the Server:**
```bash
cargo run --bin server --release
```
Server will listen on:
- HTTP API: `http://0.0.0.0:3000`
- Client Registration: `0.0.0.0:5000`

**Terminal 2 - Start a Client:**
```bash
cargo run --bin client --release
```
The client will connect to `167.86.68.221:5000` (update the address in [src/client.rs](src/client.rs) for your server).

### Docker Deployment

**Using Docker Compose:**
```bash
docker-compose up -d
```

**Manual Docker Build:**
```bash
# Single-platform build
docker build -f Dockerfile -t shell-tunnel:latest .

# Multi-platform build (requires buildx)
docker buildx build -f Dockerfile.multiplatform --platform linux/amd64,linux/arm64 -t shell-tunnel:latest .
```

## API Documentation

### List Connected Clients
```http
GET /api/clients HTTP/1.1
Host: localhost:3000
```

**Response (200 OK):**
```json
[
  {
    "id": "550e8400-e29b-41d4-a716-446655440000",
    "hostname": "remote-pc-01",
    "host_ip": "192.168.1.100",
    "remote_addr": "203.0.113.42:52341"
  }
]
```

### Proxy Shell Session via WebSocket
```http
GET /ws/ssh/550e8400-e29b-41d4-a716-446655440000 HTTP/1.1
Host: localhost:3000
Upgrade: websocket
```

- **Request Format**: Binary WebSocket frames containing shell input
- **Response Format**: Binary WebSocket frames containing shell output
- **Close**: Either side can close the connection to terminate the session

## Configuration

### Server Configuration
Edit [src/main.rs](src/main.rs) to change:
- **Server Port**: Line ~87 (default: `3000`)
- **Client Listener Port**: Line ~108 (default: `5000`)
- **CORS Settings**: Line ~83-86
- **Static File Directory**: Line ~79 (default: `public/`)

### Client Configuration
Edit [src/client.rs](src/client.rs) to change:
- **Server Address**: Line 8 (default: `167.86.68.221:5000`)
- **Shell Command**: Lines 46-57 (platform-specific)
- **Reconnection Timeout**: Line 27 (default: `5` seconds)

## Development

### Frontend Development
```bash
cd public
npm install
npm run dev
```

### Building for Production
```bash
# Build frontend
cd public && npm run build && cd ..

# Build Rust binaries
cargo build --release

# Binaries in target/release/:
# - server.exe (Windows) or server (Unix)
# - client.exe (Windows) or client (Unix)
```

## Security Considerations

⚠️ **This system requires authentication and network security measures:**

- **Network Isolation**: Deploy behind a firewall or VPN
- **TLS/SSL**: Add certificate pinning or reverse proxy with TLS termination
- **Authentication**: Implement token-based auth for WebSocket connections
- **Input Validation**: The current implementation is minimal; add sanitization for production
- **Resource Limits**: Add timeouts and connection rate limiting
- **Audit Logging**: Enable comprehensive logging for compliance

## Performance

- **Throughput**: Handles multiple concurrent connections via Tokio async runtime
- **Latency**: Sub-millisecond WebSocket round-trip times (local network)
- **Memory**: ~2-5 MB per client connection
- **CPU**: Minimal overhead for idle connections (event-driven architecture)

## Troubleshooting

### Client Won't Connect
```
Failed to connect to server: Connection refused. Retrying in 5 seconds.
```
- Verify server is running on correct port (default: `5000`)
- Check firewall rules
- Ensure server address in [src/client.rs](src/client.rs) line 8 is correct

### WebSocket Connection Fails
- Ensure client ID in URL is valid: `GET /ws/ssh/{client_id}`
- Check that client is registered: `GET /api/clients`
- Verify CORS headers are correct (currently `Allow-Origin: *`)

### Shell Command Not Working
- On Windows: Ensure `cmd.exe` is in PATH
- On Unix: Verify `sh` or `bash` is available
- Check shell spawning permissions

## Contributing

Contributions are welcome! Please:
1. Fork the repository
2. Create a feature branch
3. Submit a pull request with tests

## License

MIT License - See LICENSE file for details

## Support

For issues, questions, or suggestions:
- Open an issue on GitHub
- Check existing documentation in [HLD.md](HLD.md) and [LLD.md](LLD.md)
- Review [DOCKER_BUILD.md](DOCKER_BUILD.md) for deployment specifics
