# High-Level Design (HLD) - Shell Tunnel

## 1. System Overview

Shell Tunnel is a reverse proxy system that enables secure remote shell access through a centralized server. Remote machines run lightweight client agents that register themselves with the server. Users access shells through a web interface that communicates with the server via WebSocket connections, which are then proxied to the appropriate client's local shell.

### Core Principle
**Inversion of Connection Flow**: Instead of accepting inbound SSH connections, clients initiate outbound connections to the central server, making it suitable for machines behind NAT/firewalls.

---

## 2. High-Level Architecture

```
┌─────────────────────────────────────────────────────────────────┐
│                         INTERNET / NETWORK                      │
└──────────────────────┬──────────────────────┬───────────────────┘
                       │                      │
            ┌──────────▼──────────┐  ┌────────▼─────────┐
            │   Browser/Web UI    │  │  Remote Machine  │
            │  (React Frontend)   │  │   (Client Agent) │
            └──────────┬──────────┘  └────────┬─────────┘
                       │                      │
                       │ HTTP/WS              │ TCP
                       │                      │
            ┌──────────▼──────────────────────▼──────────┐
            │                                            │
            │         Central Server (Axum)             │
            │                                            │
            │  ┌─────────────────────────────────────┐  │
            │  │  HTTP API (Port 3000)               │  │
            │  │  - GET /api/clients                 │  │
            │  │  - GET /ws/ssh/:client_id          │  │
            │  │  - Static file serving (public/)    │  │
            │  └─────────────────────────────────────┘  │
            │                                            │
            │  ┌─────────────────────────────────────┐  │
            │  │  Client Registration (Port 5000)    │  │
            │  │  - Accept client connections        │  │
            │  │  - Parse registration metadata      │  │
            │  │  - Manage client pool               │  │
            │  └─────────────────────────────────────┘  │
            │                                            │
            │  ┌─────────────────────────────────────┐  │
            │  │  Shared State                       │  │
            │  │  - Client Pool (HashMap)            │  │
            │  │  - Active TCP streams               │  │
            │  │  - Client metadata                  │  │
            │  └─────────────────────────────────────┘  │
            │                                            │
            └────────────────────────────────────────────┘
```

---

## 3. Key Components

### 3.1 Server Component (main.rs)

**Responsibilities:**
- Manage lifecycle of remote client connections
- Expose REST API for listing clients
- Handle WebSocket upgrades for shell proxying
- Route HTTP requests for static file serving
- Maintain shared state with client metadata

**Port Usage:**
- **Port 3000**: HTTP server (API, WebSocket, static files)
- **Port 5000**: TCP listener for client registration

**Key Data Structures:**
- `AppState`: Shared state containing the client pool
- `ClientMetadata`: Hostname, IP, remote address of connected client
- `ClientInfo`: Serialized client information for API responses

### 3.2 Client Component (client.rs)

**Responsibilities:**
- Establish TCP connection to server
- Register with hostname and local IP metadata
- Spawn local shell process (platform-specific)
- Proxy bidirectional traffic between server and shell
- Implement automatic reconnection on failure

**Connection Flow:**
1. Connect to server (TCP)
2. Send registration JSON: `{"hostname": "...", "host_ip": "..."}`
3. Receive shell commands from server
4. Execute in local shell
5. Return output to server
6. Retry on disconnection

**Platform Support:**
- Windows: `cmd.exe /Q`
- Unix/Linux/macOS: `sh -l`

### 3.3 Client Pool

**Data Structure:**
```rust
HashMap<Uuid, (TcpStream, ClientMetadata)>
```

**Operations:**
- **Insert**: When a client registers
- **Remove**: When a WebSocket handler claims the client
- **Query**: When listing available clients or validating client_id

**Thread Safety:**
- Wrapped in `Arc<Mutex<...>>` for thread-safe shared access
- Async-compatible: Uses `tokio::sync::Mutex`

---

## 4. Data Flow

### 4.1 Client Registration Flow
```
Client                           Server
  │                              │
  ├─ TCP Connect ──────────────→ │
  │                              │
  ├─ Send JSON Registration ────→ │
  │  {"hostname":"PC1",          │
  │   "host_ip":"192.168.1.5"}   │
  │                              │ (Validate & Store in Pool)
  │  Connection remains open ←──┤ (Spawn shell locally)
  │  for proxying               │
```

### 4.2 Shell Session Flow
```
Browser                    Server                    Client
  │                         │                         │
  ├─ GET /api/clients ─────→│                         │
  │                         │ (Fetch from pool)       │
  │← [client list] ─────────┤                         │
  │                         │                         │
  ├─ GET /ws/ssh/:id ──────→│                         │
  │   (WebSocket upgrade)   │                         │
  │                         │ (Remove from pool)      │
  │←─ WS Connection ────────┤                         │
  │                         ├─ Use retained TCP ─────→│
  │                         │   stream                │
  │                         │                         │
  │ "ls" ────────────────→─┤─────────────────────────→│
  │                         │                         │
  │ (Binary WS frame)       │ (Forward as TCP bytes)  │
  │                         │                         │
  │                         │ (Execute in shell)      │
  │                         │                         │
  │←─────────────────────────────────────────────────┤
  │ "total 48..."           │ (Shell output)          │
  │ (Binary WS frame)       │                         │
```

### 4.3 Bidirectional Proxying (WebSocket ↔ TCP)
```
WebSocket (Browser)          TCP Stream (Client)
         │                            │
         ├─ Message::Binary ─────────→│
         │  (user typed command)      │
         │                 (shell_stdin)
         │                            │
         │                            │
         │                 ┌──────────┐
         │                 │   Shell  │
         │                 │ Process  │
         │                 └──────────┘
         │                            │
         │←──────────────────────────┤
         │ Message::Binary           │
         │ (shell output)             │
         │                 (shell_stdout)
```

---

## 5. Communication Protocols

### 5.1 Client Registration Protocol (TCP)
```
[Client] → [Server]
{
  "hostname": "DESKTOP-ABC123",
  "host_ip": "192.168.1.100"
}\n
```

### 5.2 API Protocol (HTTP REST)

**GET /api/clients**
```json
[
  {
    "id": "UUID",
    "hostname": "string",
    "host_ip": "string",
    "remote_addr": "ip:port"
  }
]
```

### 5.3 WebSocket Protocol (Binary Frames)

**Frame Type**: Binary (`Message::Binary`)
- **Upstream** (Browser → Server → Client): Command input
- **Downstream** (Client → Server → Browser): Shell output

---

## 6. Concurrency Model

**Tokio Async Runtime:**
- Server: Handles multiple concurrent connections via `tokio::spawn`
- Client Registration: Each client gets a dedicated async task
- Shell Proxying: Uses `tokio::select!` for bidirectional proxying

**Synchronization:**
- `Arc<Mutex<...>>`: Shared client pool (Tokio Mutex for async safety)
- No explicit locking contention for active sessions (removed from pool during use)

---

## 7. Error Handling Strategy

| Error Type | Client Behavior | Server Behavior |
|-----------|-----------------|-----------------|
| Network Timeout | Retry connection after 5s | Log & skip |
| Invalid JSON | Reject & disconnect | Log error |
| Shell Crash | Connection breaks | Remove from pool |
| WebSocket Close | Client pool entry remains briefly | Graceful cleanup |
| Port Already in Use | Fatal error | Fatal error |

---

## 8. Deployment Scenarios

### 8.1 Local Development
- Server: `localhost:3000` (API), `localhost:5000` (clients)
- Client: `127.0.0.1:5000`
- Frontend: Served from `public/` or `npm run dev`

### 8.2 Docker Compose
```yaml
- Server: Exposed on `0.0.0.0:3000` (user-facing)
- Client: Connects to `host.docker.internal:5000` (Windows/Mac) or `server:5000` (Linux)
- Network: Internal Docker network for inter-service communication
```

### 8.3 Cloud Deployment (Azure, AWS)
- Server: Public Load Balancer on 443 (HTTPS)
- Clients: Connect via public endpoint with TLS
- Frontend: CDN-served React bundle
- Authentication: OAuth2 or JWT tokens

---

## 9. Security Considerations

### Current Vulnerabilities
- ❌ No TLS/SSL encryption
- ❌ No authentication/authorization
- ❌ No rate limiting
- ❌ CORS allows all origins

### Recommended Hardening
- ✅ Implement TLS for all connections
- ✅ Add JWT-based authentication
- ✅ Restrict CORS to known domains
- ✅ Add request rate limiting
- ✅ Implement command filtering/sanitization
- ✅ Add audit logging for all shell commands

---

## 10. Performance Characteristics

| Metric | Value | Notes |
|--------|-------|-------|
| Max Concurrent Clients | 100K+ | Limited by OS file descriptors |
| Connection Latency | <100ms | LAN, direct connection |
| Throughput | 1Gbps+ | Theoretically limited by network |
| Memory per Client | 2-5 MB | Varies with buffer sizes |
| CPU Impact | <1% idle | Event-driven (no polling) |

---

## 11. Future Enhancements

- [ ] **TLS Support**: Encrypted client-server communication
- [ ] **Authentication**: OAuth2/SAML integration
- [ ] **Multi-tenancy**: Namespace/project separation
- [ ] **Client Groups**: Organize clients by location/department
- [ ] **Session Recording**: Audit trail of shell commands
- [ ] **Client Health Checks**: Periodic heartbeats
- [ ] **Graceful Shutdown**: Cleanly disconnect clients on server restart
- [ ] **Horizontal Scaling**: Load balancer + Redis for client registry
- [ ] **Web Terminal UI**: Full-featured xterm.js integration
