use sqlx::sqlite::{SqliteConnectOptions, SqlitePool};
use std::str::FromStr;
use std::time::Duration;

use axum::{
    extract::{ws::{Message, WebSocket, WebSocketUpgrade}, State},
    response::IntoResponse,
    routing::get,
    Router,
};
use futures_util::{SinkExt, StreamExt};
use std::sync::{atomic::{AtomicU64, Ordering}, Arc};
use tokio::sync::broadcast;

#[derive(Clone)]
struct AppState {
    count: Arc<AtomicU64>,
    tx: broadcast::Sender<u64>,
}

#[tokio::main]
async fn main() {
    // Open (or create) the database file
    let opts = SqliteConnectOptions::from_str("sqlite://reelchill.db")
        .unwrap()
        .create_if_missing(true);
    let pool = SqlitePool::connect_with(opts).await.unwrap();

    // Make the table if it doesn't exist yet, with one row for our counter
    sqlx::query("CREATE TABLE IF NOT EXISTS counter (id INTEGER PRIMARY KEY, value INTEGER NOT NULL)")
        .execute(&pool).await.unwrap();
    sqlx::query("INSERT OR IGNORE INTO counter (id, value) VALUES (1, 0)")
        .execute(&pool).await.unwrap();

    // Load the last saved count
    let saved: i64 = sqlx::query_scalar("SELECT value FROM counter WHERE id = 1")
        .fetch_one(&pool).await.unwrap();
    println!("Loaded count: {saved}");

    let (tx, _) = broadcast::channel(100);
    let state = AppState { count: Arc::new(AtomicU64::new(saved as u64)), tx };

    // Save loop: every few seconds, write the count if it changed
    let save_count = state.count.clone();
    tokio::spawn(async move {
        let mut tick = tokio::time::interval(Duration::from_secs(5));
        let mut last_saved = saved as u64;
        loop {
            tick.tick().await;
            let n = save_count.load(Ordering::Relaxed);
            if n != last_saved {
                sqlx::query("UPDATE counter SET value = ? WHERE id = 1")
                    .bind(n as i64)
                    .execute(&pool).await.unwrap();
                last_saved = n;
                println!("Saved count: {n}");
            }
        }
    });

    let app = Router::new().route("/ws", get(ws_handler)).with_state(state);

    let listener = tokio::net::TcpListener::bind("127.0.0.1:3000").await.unwrap();
    println!("Server running on ws://127.0.0.1:3000/ws");
    axum::serve(listener, app).await.unwrap();
}

async fn ws_handler(ws: WebSocketUpgrade, State(state): State<AppState>) -> impl IntoResponse {
    ws.on_upgrade(move |socket| handle_socket(socket, state))
}

async fn handle_socket(socket: WebSocket, state: AppState) {
    let (mut sender, mut receiver) = socket.split();
    let mut rx = state.tx.subscribe();

    // Send the current count as soon as someone connects
    let current = state.count.load(Ordering::Relaxed);
    let _ = sender.send(Message::Text(current.to_string().into())).await;

    // Push every new count out to this player
    let mut send_task = tokio::spawn(async move {
        while let Ok(n) = rx.recv().await {
            if sender.send(Message::Text(n.to_string().into())).await.is_err() {
                break;
            }
        }
    });

    // Listen for clicks from this player
    let count = state.count.clone();
    let tx = state.tx.clone();
    let mut recv_task = tokio::spawn(async move {
        while let Some(Ok(msg)) = receiver.next().await {
            if let Message::Text(text) = msg {
                if text.as_str() == "click" {
                    let n = count.fetch_add(1, Ordering::Relaxed) + 1;
                    let _ = tx.send(n);
                }
            }
        }
    });

    tokio::select! {
        _ = &mut send_task => recv_task.abort(),
        _ = &mut recv_task => send_task.abort(),
    }
}