// The game's rules and numbers, read from game.json when the server starts.
// Change a number there and restart the server; no code changes needed.
use serde::{Deserialize, Serialize};
use std::collections::HashMap;

#[derive(Deserialize, Serialize, Clone)]
#[serde(rename_all = "camelCase")]
pub struct Config {
    pub typing: Typing,
    pub xp_per_level: f64,
    pub boss: BossCfg,
    pub chain: HashMap<String, Vec<String>>,
    pub worm_jump: HashMap<String, f64>,
    pub bait_spots: usize,
    pub perks: HashMap<String, String>,
    pub weekly_species: usize,
    pub coins_per_player: f64,
    pub clean_catch_bonus: f64,
    pub tank_slots: usize,
    pub rarity: HashMap<String, RarityCfg>,
    pub shiny_chance: f64,
    pub shiny_price_multiplier: f64,
    pub pack_price: f64,
    pub fish: Vec<Fish>,
    pub boat_seats: usize,
    pub hats: Vec<Hat>,
    pub daily_tasks: DailyTasks,
    pub weekly_fallback_coins: f64,
}

#[derive(Deserialize, Serialize, Clone)]
#[serde(rename_all = "camelCase")]
pub struct Typing {
    pub min_wait: f64,
    pub max_wait: f64,
    pub escape_per_second: f64,
    pub levels: HashMap<String, Level>,
    pub text: HashMap<String, Vec<String>>,
}

#[derive(Deserialize, Serialize, Clone)]
#[serde(rename_all = "camelCase")]
pub struct Level {
    pub words_per_minute: f64,
    pub grace_seconds: f64,
    pub mistake_penalty: f64,
}

#[derive(Deserialize, Serialize, Clone)]
#[serde(rename_all = "camelCase")]
pub struct BossCfg {
    pub check_every: u64,
    pub chance: f64,
    pub wait_to_join: u64,
    pub min_crew: usize,
    pub fight_seconds: f64,
    pub damage_per_word: f64,
    pub crew_damage: f64,
    pub typo_heal: f64,
    pub words: Vec<String>,
}

#[derive(Deserialize, Serialize, Clone)]
pub struct RarityCfg {
    pub weight: f64,
    pub price: f64,
}

#[derive(Deserialize, Serialize, Clone)]
pub struct Fish {
    pub id: String,
    pub name: String,
    pub rarity: String,
    pub size: [f64; 2],
    #[serde(default)]
    pub still: bool,
    #[serde(default)]
    pub boss: bool,
    pub color: Vec<String>,
    pub shiny: Vec<String>,
}

#[derive(Deserialize, Serialize, Clone)]
pub struct Hat {
    pub id: String,
    pub rarity: String,
}

#[derive(Deserialize, Serialize, Clone)]
#[serde(rename_all = "camelCase")]
pub struct DailyTasks {
    pub common_pay: f64,
    pub rare_pay: f64,
    pub special_pay: f64,
}

impl Config {
    pub fn load(path: &str) -> Config {
        let text = std::fs::read_to_string(path).unwrap_or_else(|e| panic!("Couldn't read {path}: {e}"));
        let cfg: Config = serde_json::from_str(&text).unwrap_or_else(|e| panic!("{path} has a mistake in it: {e}"));
        // Catch typos in the food chain early, instead of crashing mid-game.
        for (bait, prey) in &cfg.chain {
            for id in prey {
                assert!(cfg.fish(id).is_some(), "game.json: chain.{bait} lists '{id}', which isn't in the fish list");
            }
        }
        cfg
    }

    pub fn fish(&self, id: &str) -> Option<&Fish> {
        self.fish.iter().find(|f| f.id == id)
    }

    /// What the browser gets: everything except the typing prompts, so nobody
    /// can read the text ahead of a bite.
    pub fn for_client(&self) -> serde_json::Value {
        let mut value = serde_json::to_value(self).unwrap();
        value["typing"].as_object_mut().unwrap().remove("text");
        value
    }
}
