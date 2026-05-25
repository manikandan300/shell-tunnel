// main.rs

// --- Explicit Imports ---
// Axum core components
use axum::{
    http::StatusCode,
    response::{IntoResponse, Json},
    routing::get,
    Router,
};
// Axum extractors
use axum::extract::{Path, State, WebSocketUpgrade};
// Axum WebSocket components
use axum::extract::ws::{Message, WebSocket};

// Futures utilities for stream/sink handling
use futures_util::{SinkExt, StreamExt};

// Serde for JSON serialization/deserialization
use serde::{Deserialize, Serialize};

// Standard library components
use std::{collections::HashMap, net::SocketAddr, sync::Arc};

// Tokio components for asynchronous I/O and synchronization
use tokio::io::{AsyncBufReadExt, AsyncReadExt, AsyncWriteExt, BufReader};
use tokio::net::{TcpListener, TcpStream};
use tokio::sync::Mutex;

// Tower HTTP for CORS middleware and static file serving
use tower_http::cors::{Any, CorsLayer};
use tower_http::services::{ServeDir, ServeFile};

// UUID for generating unique client IDs
use uuid::Uuid;

// --- Shared State and Data Structures ---

#[derive(Clone)]
struct AppState {
    client_pool: Arc<Mutex<HashMap<Uuid, (TcpStream, ClientMetadata)>>>,
}

#[derive(Serialize, Deserialize, Clone)]
struct ClientMetadata {
    hostname: String,
    host_ip: String,
    remote_addr: String,
}

#[derive(Serialize, Deserialize, Clone)]
struct ClientInfo {
    id: Uuid,
    hostname: String,
    host_ip: String,
    remote_addr: String,
}

// --- Main Application Logic ---

#[tokio::main]
async fn main() {
    // Initialize the shared state
    let state = AppState {
        client_pool: Arc::new(Mutex::new(HashMap::new())),
    };

    // Start a separate task for listening to remote clients (on port 8080)
    let client_listener_state = state.clone();
    tokio::spawn(async move {
        listen_for_clients(client_listener_state).await;
    });

    // --- Router Setup ---
    // This combines the API routes with the static file service.
    let app = Router::new()
        // API and WebSocket routes
        .route("/api/clients", get(get_clients_handler))
        .route("/ws/ssh/:client_id", get(ssh_websocket_handler))
        // Static file serving as a fallback
        .fallback_service(
            ServeDir::new("public")
                .not_found_service(ServeFile::new("public/index.html")),
        )
        .with_state(state)
        .layer(
            CorsLayer::new()
                .allow_origin(Any)
                .allow_methods(Any)
                .allow_headers(Any),
        );

    // Run the web server on port 3000
    let listener = TcpListener::bind("0.0.0.0:3000").await.unwrap();
    println!("Web server listening on http://0.0.0.0:3000");
    println!("Serving static files from the 'public' directory.");
    axum::serve(listener, app).await.unwrap();
}

// --- Task and Handler Functions ---

// Listens for incoming remote clients on port 8080
async fn listen_for_clients(state: AppState) {
    let listener = TcpListener::bind("0.0.0.0:5000").await.unwrap();
    println!("Listening for remote clients on 0.0.0.0:5000");

    while let Ok((stream, addr)) = listener.accept().await {
        let client_id = Uuid::new_v4();
        println!("Client {} connected from {}", client_id, addr);

        match read_client_registration(stream, addr).await {
            Ok((stream, metadata)) => {
                println!(
                    "Client {} registered: {} @ {}",
                    client_id, metadata.hostname, metadata.host_ip
                );
                state
                    .client_pool
                    .lock()
                    .await
                    .insert(client_id, (stream, metadata));
            }
            Err(err) => {
                eprintln!("Failed to register client {}: {}", client_id, err);
            }
        }
    }
}

async fn read_client_registration(
    stream: TcpStream,
    addr: SocketAddr,
) -> anyhow::Result<(TcpStream, ClientMetadata)> {
    let mut reader = BufReader::new(stream);
    let mut buffer = Vec::new();
    let bytes_read = reader.read_until(b'\n', &mut buffer).await?;
    if bytes_read == 0 {
        anyhow::bail!("client disconnected before sending registration");
    }

    let raw = String::from_utf8_lossy(&buffer);
    #[derive(Deserialize)]
    struct ClientRegistration {
        hostname: String,
        host_ip: String,
    }

    let registration: ClientRegistration = serde_json::from_str(raw.trim_end())?;
    let metadata = ClientMetadata {
        hostname: registration.hostname,
        host_ip: registration.host_ip,
        remote_addr: addr.to_string(),
    };

    Ok((reader.into_inner(), metadata))
}

// Handler for GET /api/clients - returns a JSON list of all connected clients
async fn get_clients_handler(State(state): State<AppState>) -> impl IntoResponse {
    let mut clients = Vec::new();
    let pool = state.client_pool.lock().await;

    for (id, (_, metadata)) in pool.iter() {
        clients.push(ClientInfo {
            id: *id,
            hostname: metadata.hostname.clone(),
            host_ip: metadata.host_ip.clone(),
            remote_addr: metadata.remote_addr.clone(),
        });
    }

    (StatusCode::OK, Json(clients))
}

// Handler for the WebSocket connection at /ws/ssh/:client_id
async fn ssh_websocket_handler(
    ws: WebSocketUpgrade,
    Path(client_id): Path<Uuid>,
    State(state): State<AppState>,
) -> impl IntoResponse {
    if let Some((client_stream, _)) = state.client_pool.lock().await.remove(&client_id) {
        ws.on_upgrade(move |socket| proxy_ssh_over_websocket(socket, client_stream))
    } else {
        (StatusCode::NOT_FOUND, "Client not found").into_response()
    }
}

// Proxies data between the browser's WebSocket and the remote client's TCP socket
async fn proxy_ssh_over_websocket(websocket: WebSocket, mut tcp_stream: TcpStream) {
    let (mut ws_sender, mut ws_receiver) = websocket.split();
    let (mut tcp_reader, mut tcp_writer) = tokio::io::split(&mut tcp_stream);

    let tcp_to_ws = async move {
        let mut buffer = [0; 4096];
        loop {
            match tcp_reader.read(&mut buffer).await {
                Ok(0) => break,
                Ok(n) => {
                    if ws_sender
                        .send(Message::Binary(buffer[..n].to_vec()))
                        .await
                        .is_err()
                    {
                        break;
                    }
                }
                Err(_) => break,
            }
        }
    };

    let ws_to_tcp = async move {
        while let Some(Ok(msg)) = ws_receiver.next().await {
            match msg {
                Message::Binary(data) => {
                    if tcp_writer.write_all(&data).await.is_err() {
                        break;
                    }
                }
                Message::Close(_) => break,
                _ => {}
            }
        }
    };

    tokio::select! {
        _ = tcp_to_ws => {},
        _ = ws_to_tcp => {},
    }

    println!("SSH session finished for a client.");
}
