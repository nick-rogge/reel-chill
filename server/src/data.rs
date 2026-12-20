// What gets saved in the database. Each player's progress and each boat's
// shared state are stored as one JSON document, so adding a field later is just
// adding it here with a default; old saves keep loading.
use serde::{Deserialize, Serialize};
use std::collections::HashMap;

#[derive(Serialize, Deserialize, Clone)]
#[serde(rename_all = "camelCase", default)]
pub struct PlayerData {
    pub name: String,
    pub color: String,
    pub coins: f64,
    pub xp: f64,
    pub dex: HashMap<String, DexEntry>,
    pub hats: Vec<String>,
    pub wearing: Option<String>,
    pub biggest: Option<Biggest>,
    pub tank: Vec<TankFish>,
    pub pending: Option<Pending>,
    /// Fish saved as bait, by species id.
    #[serde(rename = "box")]
    pub bait_box: Vec<String>,
    pub golden: u32,
    pub last_boat: Option<String>,
    pub next_key: u64,
}

impl Default for PlayerData {
    fn default() -> Self {
        PlayerData {
            name: String::new(),
            color: "#42ecf8".into(),
            coins: 0.0,
            xp: 0.0,
            dex: HashMap::new(),
            hats: vec![],
            wearing: None,
            biggest: None,
            tank: vec![],
            pending: None,
            bait_box: vec![],
            golden: 0,
            last_boat: None,
            next_key: 1,
        }
    }
}

#[derive(Serialize, Deserialize, Clone, Default)]
pub struct DexEntry {
    pub count: u64,
    pub best: f64,
    pub shiny: bool,
}

#[derive(Serialize, Deserialize, Clone)]
pub struct Biggest {
    pub id: String,
    pub size: f64,
    pub shiny: bool,
}

#[derive(Serialize, Deserialize, Clone)]
pub struct Pending {
    pub id: String,
    pub size: f64,
    pub shiny: bool,
    pub value: f64,
}

#[derive(Serialize, Deserialize, Clone)]
pub struct TankFish {
    pub key: String,
    pub id: String,
    pub size: f64,
    pub shiny: bool,
    pub value: f64,
    pub name: String,
    pub by: String,
}

/// One line in the boat's catch log.
#[derive(Serialize, Deserialize, Clone)]
pub struct LogEntry {
    pub player: i64,
    pub name: String,
    pub fish: String,
    pub size: f64,
    pub shiny: bool,
    pub value: f64,
    pub at: u64, // milliseconds since 1970
}

#[derive(Serialize, Deserialize, Clone, Default)]
#[serde(rename_all = "camelCase", default)]
pub struct BoatData {
    pub port: Option<Port>,
    pub tasks: DayTasks,
    pub week: WeekTasks,
    pub boss_day: String,
    pub log: Vec<LogEntry>,
}

#[derive(Serialize, Deserialize, Clone)]
pub struct Port {
    pub name: String,
    pub lat: f64,
    pub lon: f64,
}

#[derive(Serialize, Deserialize, Clone, Default)]
pub struct DayTasks {
    pub day: String,
    pub done: [u32; 3],
    pub paid: [bool; 3],
}

#[derive(Serialize, Deserialize, Clone, Default)]
pub struct WeekTasks {
    pub key: String,
    pub seen: Vec<String>,
    pub paid: bool,
}

pub fn now_ms() -> u64 {
    std::time::SystemTime::now().duration_since(std::time::UNIX_EPOCH).unwrap().as_millis() as u64
}

/// Today's date on the server, as YYYY-MM-DD.
pub fn today() -> String {
    days_to_date(now_ms() / 86_400_000)
}

/// The Monday this week started on, as YYYY-MM-DD.
pub fn monday() -> String {
    let days = now_ms() / 86_400_000;
    // 1970-01-01 was a Thursday, so Monday is 3 days before it.
    days_to_date(days - (days + 3) % 7)
}

fn days_to_date(days: u64) -> String {
    // Civil-from-days (Howard Hinnant), in UTC.
    let z = days as i64 + 719_468;
    let era = z.div_euclid(146_097);
    let doe = z - era * 146_097;
    let yoe = (doe - doe / 1460 + doe / 36_524 - doe / 146_096) / 365;
    let doy = doe - (365 * yoe + yoe / 4 - yoe / 100);
    let mp = (5 * doy + 2) / 153;
    let d = doy - (153 * mp + 2) / 5 + 1;
    let m = if mp < 10 { mp + 3 } else { mp - 9 };
    let y = yoe + era * 400 + if m <= 2 { 1 } else { 0 };
    format!("{y:04}-{m:02}-{d:02}")
}
