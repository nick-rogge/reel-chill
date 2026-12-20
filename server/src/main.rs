// Reel Chill game server.
//
// Each browser opens one WebSocket. The first message says who they are (a
// guest token for now) and which boat they want; after that the server
// decides everything that matters and tells the crew what happened.
mod boat;
mod config;
mod data;
mod rules;

use axum::{
    Router,
    extract::{
        State,
        ws::{Message, WebSocket, WebSocketUpgrade},
    },
    response::IntoResponse,
    routing::get,
};
use boat::{Boat, ClientMsg, Effect};
use config::Config;
use data::{BoatData, PlayerData, Port};
use futures_util::{SinkExt, StreamExt};
use serde_json::{Value, json};
use sqlx::Row;
use sqlx::sqlite::{SqliteConnectOptions, SqlitePool};
use std::collections::HashMap;
use std::str::FromStr;
use std::sync::atomic::{AtomicU64, Ordering};
use std::sync::{Arc, Mutex as StdMutex};
use std::time::Duration;
use tokio::sync::{Mutex, mpsc};
use tower_http::services::{ServeDir, ServeFile};

/// Boat codes: no look-alikes (O/0, I/1), same as the front end.
const LETTERS: &str = "ABCDEFGHJKLMNPQRSTUVWXYZ23456789";
/// Sent down a connection's queue to close it.
const CLOSE: &str = "\u{0}close";

struct App {
    db: SqlitePool,
    cfg: Config,
    client_cfg: Value,
    boats: StdMutex<HashMap<String, Arc<Mutex<Boat>>>>,
    /// Who is connected right now: player id -> (boat code, connection id).
    online: StdMutex<HashMap<i64, (String, u64)>>,
    saves: mpsc::UnboundedSender<Save>,
    conns: AtomicU64,
    dev: bool,
    http: reqwest::Client,
}
type Shared = Arc<App>;

enum Save {
    Player(i64, String),
    Boat(String, String),
}

#[tokio::main]
async fn main() {
    let dev = std::env::var("REELCHILL_DEV").is_ok_and(|v| v == "1");
    let cfg = Config::load("game.json");

    let opts = SqliteConnectOptions::from_str("sqlite://reelchill.db").unwrap().create_if_missing(true);
    let db = SqlitePool::connect_with(opts).await.unwrap();
    sqlx::raw_sql(include_str!("../schema.sql")).execute(&db).await.unwrap();

    let (saves, save_rx) = mpsc::unbounded_channel();
    tokio::spawn(saver(db.clone(), save_rx));

    let app: Shared = Arc::new(App {
        client_cfg: cfg.for_client(),
        cfg,
        db,
        boats: StdMutex::new(HashMap::new()),
        online: StdMutex::new(HashMap::new()),
        saves,
        conns: AtomicU64::new(0),
        dev,
        http: reqwest::Client::builder().timeout(Duration::from_secs(10)).build().unwrap(),
    });

    tokio::spawn(save_loop(app.clone()));
    tokio::spawn(weather_loop(app.clone()));
    tokio::spawn(shutdown(app.clone()));

    // In production the server also hands out the built front end (client/dist).
    let dist = std::env::var("REELCHILL_DIST").unwrap_or_else(|_| "../client/dist".into());
    let site = ServeDir::new(&dist).fallback(ServeFile::new(format!("{dist}/index.html")));
    let router = Router::new().route("/ws", get(ws_handler)).fallback_service(site).with_state(app);

    let host = std::env::var("HOST").unwrap_or_else(|_| "127.0.0.1".into());
    let port = std::env::var("PORT").unwrap_or_else(|_| "3000".into());
    let listener = tokio::net::TcpListener::bind(format!("{host}:{port}")).await.unwrap();
    println!("Reel Chill server on http://{host}:{port} (WebSocket at /ws){}", if dev { " [dev mode]" } else { "" });
    axum::serve(listener, router).await.unwrap();
}

async fn ws_handler(ws: WebSocketUpgrade, State(app): State<Shared>) -> impl IntoResponse {
    ws.on_upgrade(move |socket| connection(socket, app))
}

async fn connection(socket: WebSocket, app: Shared) {
    let (mut sink, mut stream) = socket.split();
    let (tx, mut rx) = mpsc::unbounded_channel::<String>();
    let writer = tokio::spawn(async move {
        while let Some(text) = rx.recv().await {
            if text == CLOSE || sink.send(Message::Text(text.into())).await.is_err() {
                break;
            }
        }
        let _ = sink.close().await;
    });

    // The first message has to say who this is and where they want to go.
    let hello = loop {
        match stream.next().await {
            Some(Ok(Message::Text(text))) => break serde_json::from_str::<ClientMsg>(&text).ok(),
            Some(Ok(_)) => continue,
            _ => return,
        }
    };
    let Some(ClientMsg::Hello { token, boat, create }) = hello else { return };
    let conn = app.conns.fetch_add(1, Ordering::Relaxed) + 1;
    let (pid, boat) = match board(&app, &token, boat, create, conn, tx.clone()).await {
        Ok(joined) => joined,
        Err(text) => {
            let _ = tx.send(json!({ "type": "error", "text": text }).to_string());
            let _ = tx.send(CLOSE.into());
            let _ = writer.await;
            return;
        }
    };

    while let Some(Ok(msg)) = stream.next().await {
        let Message::Text(text) = msg else { continue };
        let Ok(msg) = serde_json::from_str::<ClientMsg>(&text) else { continue };
        let mut b = boat.lock().await;
        if b.members.get(&pid).is_none_or(|m| m.conn != conn) {
            break; // this tab was replaced by a newer one
        }
        let effects = b.handle(&app.cfg, pid, msg, app.dev);
        drop(b);
        run(&app, &boat, effects);
    }

    // Gone: save their progress and free the seat.
    let mut b = boat.lock().await;
    if let Some(player) = b.remove(&app.cfg, pid, Some(conn)) {
        save_player(&app, pid, &player);
    }
    {
        let mut online = app.online.lock().unwrap();
        if online.get(&pid).is_some_and(|(_, c)| *c == conn) {
            online.remove(&pid);
        }
    }
    close_if_empty(&app, &mut b);
    drop(b);
    let _ = tx.send(CLOSE.into());
    let _ = writer.await;
}

/// Puts a player on a boat: theirs, a friend's (by code) or a brand new one.
async fn board(
    app: &Shared,
    token: &str,
    code: Option<String>,
    create: bool,
    conn: u64,
    tx: mpsc::UnboundedSender<String>,
) -> Result<(i64, Arc<Mutex<Boat>>), String> {
    let valid = (16..=64).contains(&token.len()) && token.chars().all(|c| c.is_ascii_alphanumeric() || c == '-');
    if !valid {
        return Err("Your browser sent a broken player id. Try clearing this site's data.".into());
    }
    let (pid, mut player) = load_player(app, token).await?;

    // Work out where they're going before touching anything else.
    let wanted = code.map(|c| c.trim().to_uppercase()).filter(|c| !c.is_empty());
    let mut target = None;
    if let Some(code) = &wanted {
        if code.len() != 6 || !code.chars().all(|c| LETTERS.contains(c)) {
            return Err("Boat codes are 6 letters and numbers.".into());
        }
        target = Some(load_boat(app, code).await?.ok_or(format!("There's no boat with the code {code}."))?);
    }

    // Already playing in another tab? Close that one and carry on with its progress.
    let previous = app.online.lock().unwrap().get(&pid).cloned();
    if let Some((old_code, _)) = previous {
        let old = app.boats.lock().unwrap().get(&old_code).cloned();
        if let Some(old) = old {
            let mut b = old.lock().await;
            if let Some(m) = b.members.get(&pid) {
                m.send(json!({ "type": "kicked", "text": "Reel Chill was opened in another tab, so this one stopped." }));
                let _ = m.tx.send(CLOSE.into());
            }
            if let Some(fresh) = b.remove(&app.cfg, pid, None) {
                player = fresh;
            }
            close_if_empty(app, &mut b);
        }
    }

    if target.is_none() && !create {
        if let Some(last) = player.last_boat.clone() {
            target = load_boat(app, &last).await?;
        }
    }
    let boat = match target {
        Some(boat) => boat,
        None => new_boat(app, pid).await?,
    };

    let b = boat.lock().await;
    if b.closed {
        // It was saved and dropped while we waited; load it again.
        let code = b.code.clone();
        drop(b);
        let boat = load_boat(app, &code).await?.ok_or("That boat just sank. Try again.")?;
        return finish_boarding(app, pid, player, boat, conn, tx).await;
    }
    drop(b);
    finish_boarding(app, pid, player, boat, conn, tx).await
}

async fn finish_boarding(
    app: &Shared,
    pid: i64,
    player: PlayerData,
    boat: Arc<Mutex<Boat>>,
    conn: u64,
    tx: mpsc::UnboundedSender<String>,
) -> Result<(i64, Arc<Mutex<Boat>>), String> {
    let mut b = boat.lock().await;
    let Some(seat) = b.free_seat(app.cfg.boat_seats) else {
        save_player(app, pid, &player);
        return Err(format!("Boat {} is full ({} aboard).", b.code, app.cfg.boat_seats));
    };
    b.add(pid, conn, tx, player, seat);
    b.welcome(&app.cfg, pid, &app.client_cfg, app.dev);
    b.broadcast_tasks(&app.cfg);
    app.online.lock().unwrap().insert(pid, (b.code.clone(), conn));
    let needs_weather = b.data.port.is_some() && b.weather_at.is_none();
    drop(b);
    if needs_weather {
        run(app, &boat, vec![Effect::CheckWeather]);
    }
    Ok((pid, boat))
}

// ---- the database

async fn load_player(app: &Shared, token: &str) -> Result<(i64, PlayerData), String> {
    let row = sqlx::query("SELECT id, data FROM players WHERE token = ?")
        .bind(token)
        .fetch_optional(&app.db)
        .await
        .map_err(|e| format!("Database error: {e}"))?;
    if let Some(row) = row {
        let data: String = row.get("data");
        return Ok((row.get("id"), serde_json::from_str(&data).unwrap_or_default()));
    }
    let player = PlayerData::default();
    let now = data::now_ms() as i64;
    let done = sqlx::query("INSERT INTO players (token, data, created_at, updated_at) VALUES (?, ?, ?, ?)")
        .bind(token)
        .bind(serde_json::to_string(&player).unwrap())
        .bind(now)
        .bind(now)
        .execute(&app.db)
        .await
        .map_err(|e| format!("Database error: {e}"))?;
    Ok((done.last_insert_rowid(), player))
}

/// The boat with this code, from memory or the database. None if it doesn't exist.
async fn load_boat(app: &Shared, code: &str) -> Result<Option<Arc<Mutex<Boat>>>, String> {
    if let Some(b) = app.boats.lock().unwrap().get(code) {
        return Ok(Some(b.clone()));
    }
    let row = sqlx::query("SELECT owner_id, style, data FROM boats WHERE code = ?")
        .bind(code)
        .fetch_optional(&app.db)
        .await
        .map_err(|e| format!("Database error: {e}"))?;
    let Some(row) = row else { return Ok(None) };
    let data: String = row.get("data");
    let boat = Boat::new(code.to_string(), row.get("owner_id"), row.get("style"), serde_json::from_str(&data).unwrap_or_default());
    // Someone else may have loaded it at the same moment; keep theirs if so.
    let mut boats = app.boats.lock().unwrap();
    Ok(Some(boats.entry(code.to_string()).or_insert_with(|| Arc::new(Mutex::new(boat))).clone()))
}

async fn new_boat(app: &Shared, owner: i64) -> Result<Arc<Mutex<Boat>>, String> {
    let letters: Vec<char> = LETTERS.chars().collect();
    for _ in 0..20 {
        let code: String = (0..6).map(|_| *rules::pick(&letters)).collect();
        let now = data::now_ms() as i64;
        let made = sqlx::query("INSERT OR IGNORE INTO boats (code, owner_id, style, data, created_at, updated_at) VALUES (?, ?, 'classic', ?, ?, ?)")
            .bind(&code)
            .bind(owner)
            .bind(serde_json::to_string(&BoatData::default()).unwrap())
            .bind(now)
            .bind(now)
            .execute(&app.db)
            .await
            .map_err(|e| format!("Database error: {e}"))?;
        if made.rows_affected() == 1 {
            return load_boat(app, &code).await?.ok_or_else(|| "Couldn't make a boat.".into());
        }
    }
    Err("Couldn't find a free boat code. Try again.".into())
}

fn save_player(app: &Shared, pid: i64, player: &PlayerData) {
    let _ = app.saves.send(Save::Player(pid, serde_json::to_string(player).unwrap()));
}

/// The last one off saves the boat and takes it out of memory.
fn close_if_empty(app: &Shared, b: &mut Boat) {
    if !b.members.is_empty() || b.closed {
        return;
    }
    b.closed = true;
    let _ = app.saves.send(Save::Boat(b.code.clone(), serde_json::to_string(&b.data).unwrap()));
    app.boats.lock().unwrap().remove(&b.code);
}

/// Writes saves one at a time, in order, so a newer save never loses to an older one.
async fn saver(db: SqlitePool, mut rx: mpsc::UnboundedReceiver<Save>) {
    while let Some(job) = rx.recv().await {
        let now = data::now_ms() as i64;
        let result = match &job {
            Save::Player(id, json) => sqlx::query("UPDATE players SET data = ?, updated_at = ? WHERE id = ?")
                .bind(json)
                .bind(now)
                .bind(id)
                .execute(&db)
                .await,
            Save::Boat(code, json) => sqlx::query("UPDATE boats SET data = ?, updated_at = ? WHERE code = ?")
                .bind(json)
                .bind(now)
                .bind(code)
                .execute(&db)
                .await,
        };
        if let Err(e) = result {
            eprintln!("Couldn't save: {e}");
        }
    }
}

fn all_boats(app: &Shared) -> Vec<Arc<Mutex<Boat>>> {
    app.boats.lock().unwrap().values().cloned().collect()
}

/// Every 10 seconds, write whatever changed.
async fn save_loop(app: Shared) {
    let mut tick = tokio::time::interval(Duration::from_secs(10));
    loop {
        tick.tick().await;
        for boat in all_boats(&app) {
            let mut b = boat.lock().await;
            for (id, m) in b.members.iter_mut().filter(|(_, m)| m.dirty) {
                m.dirty = false;
                save_player(&app, *id, &m.player);
            }
            if b.dirty {
                b.dirty = false;
                let _ = app.saves.send(Save::Boat(b.code.clone(), serde_json::to_string(&b.data).unwrap()));
            }
        }
    }
}

/// Ctrl+C: save everyone straight away, then stop.
async fn shutdown(app: Shared) {
    let _ = tokio::signal::ctrl_c().await;
    println!("\nSaving everyone before stopping...");
    for boat in all_boats(&app) {
        let b = boat.lock().await;
        for (id, m) in &b.members {
            let _ = sqlx::query("UPDATE players SET data = ? WHERE id = ?")
                .bind(serde_json::to_string(&m.player).unwrap())
                .bind(id)
                .execute(&app.db)
                .await;
        }
        let _ = sqlx::query("UPDATE boats SET data = ? WHERE code = ?")
            .bind(serde_json::to_string(&b.data).unwrap())
            .bind(&b.code)
            .execute(&app.db)
            .await;
    }
    std::process::exit(0);
}

// ---- timers and the weather

fn run(app: &Shared, boat: &Arc<Mutex<Boat>>, effects: Vec<Effect>) {
    for effect in effects {
        let (app, boat) = (app.clone(), boat.clone());
        tokio::spawn(async move {
            let sleep = |s: f64| tokio::time::sleep(Duration::from_secs_f64(s.max(0.0)));
            match effect {
                Effect::Bite { player, line, after } => {
                    sleep(after).await;
                    let more = boat.lock().await.bite(&app.cfg, player, line);
                    run(&app, &boat, more);
                }
                Effect::Timeout { player, line, after } => {
                    sleep(after).await;
                    boat.lock().await.timeout(&app.cfg, player, line);
                }
                Effect::BossExpire { id, after } => {
                    sleep(after).await;
                    boat.lock().await.boss_expire(id);
                }
                Effect::BossTicks { id } => loop {
                    sleep(0.25).await;
                    if !boat.lock().await.boss_tick(&app.cfg, id) {
                        break;
                    }
                },
                Effect::Surface { after } => {
                    sleep(after).await;
                    let more = boat.lock().await.surface(&app.cfg);
                    run(&app, &boat, more);
                }
                Effect::FindPort { city } => {
                    let port = find_port(&app.http, &city).await;
                    let more = boat.lock().await.port_found(port);
                    run(&app, &boat, more);
                }
                Effect::CheckWeather => {
                    let port = boat.lock().await.data.port.clone();
                    let Some(port) = port else { return };
                    match is_raining(&app.http, &port).await {
                        Ok(raining) => boat.lock().await.weather_result(raining),
                        Err(e) => eprintln!("Weather check for {} failed: {e}", port.name),
                    }
                }
            }
        });
    }
}

/// Once a minute: refresh old weather, and give the boss its chance to surface.
async fn weather_loop(app: Shared) {
    let mut tick = tokio::time::interval(Duration::from_secs(app.cfg.boss.check_every.max(5)));
    loop {
        tick.tick().await;
        for boat in all_boats(&app) {
            let mut b = boat.lock().await;
            let mut effects = vec![];
            let stale = b.weather_at.is_none_or(|t| t.elapsed() > Duration::from_secs(15 * 60));
            if b.data.port.is_some() && stale {
                b.weather_at = Some(std::time::Instant::now()); // don't ask again while this one is out
                effects.push(Effect::CheckWeather);
            }
            effects.extend(b.boss_chance(&app.cfg));
            drop(b);
            run(&app, &boat, effects);
        }
    }
}

fn encode(text: &str) -> String {
    text.bytes()
        .map(|b| match b {
            b'A'..=b'Z' | b'a'..=b'z' | b'0'..=b'9' | b'-' | b'_' | b'.' | b'~' => (b as char).to_string(),
            _ => format!("%{b:02X}"),
        })
        .collect()
}

// Real rain at the boat's home port, from the free Open-Meteo service. Only the
// city name is sent. (Open-Meteo asks commercial apps to use a paid plan.)
async fn find_port(http: &reqwest::Client, city: &str) -> Result<Port, String> {
    let url = format!("https://geocoding-api.open-meteo.com/v1/search?count=1&name={}", encode(city));
    let data: Value = http.get(url).send().await.map_err(|_| "The weather service did not answer.")?.json().await.map_err(|_| "The weather service sent something odd.")?;
    let hit = &data["results"][0];
    let (Some(lat), Some(lon), Some(name)) = (hit["latitude"].as_f64(), hit["longitude"].as_f64(), hit["name"].as_str()) else {
        return Err("No city found with that name.".into());
    };
    let region = hit["admin1"].as_str().or(hit["country"].as_str()).unwrap_or("");
    Ok(Port { name: format!("{name}, {region}"), lat, lon })
}

async fn is_raining(http: &reqwest::Client, port: &Port) -> Result<bool, String> {
    let url = format!(
        "https://api.open-meteo.com/v1/forecast?latitude={}&longitude={}&current=precipitation,weather_code",
        port.lat, port.lon
    );
    let data: Value = http.get(url).send().await.map_err(|e| e.to_string())?.json().await.map_err(|e| e.to_string())?;
    let code = data["current"]["weather_code"].as_i64().unwrap_or(0); // 51-67 drizzle and rain, 80-82 showers, 95+ storms
    let wet = data["current"]["precipitation"].as_f64().unwrap_or(0.0) > 0.0;
    Ok(wet || (51..=67).contains(&code) || (80..=82).contains(&code) || code >= 95)
}
