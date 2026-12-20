// The fishing rules, as plain functions. Nothing here knows about sockets or the
// database, which makes it the easiest place to change how the game plays.
use crate::config::{Config, Fish, Level};
use crate::data::PlayerData;

pub fn random() -> f64 {
    rand::random::<f64>()
}

pub fn pick<T>(list: &[T]) -> &T {
    &list[((random() * list.len() as f64) as usize).min(list.len() - 1)]
}

/// Coins go to one decimal place.
pub fn round(coins: f64) -> f64 {
    (coins * 10.0).round() / 10.0
}

pub fn price_of(cfg: &Config, rarity: &str, shiny: bool) -> f64 {
    cfg.rarity[rarity].price * if shiny { cfg.shiny_price_multiplier } else { 1.0 }
}

/// Extra coins on each catch for every person aboard (you included).
pub fn crew_bonus(cfg: &Config, crew: usize) -> f64 {
    round(cfg.coins_per_player * crew as f64)
}

// ---- the tank is your build: each kind of fish in it switches on a perk

pub fn has(p: &PlayerData, id: &str) -> bool {
    p.tank.iter().any(|f| f.id == id)
}

pub fn box_size(cfg: &Config, p: &PlayerData) -> usize {
    cfg.bait_spots + if has(p, "crab") { 2 } else { 0 }
}

/// The typing settings for one cast, after the player's tank perks.
pub struct Line {
    pub wait: f64,
    pub text: String,
    pub par: f64,
    pub penalty: f64,
    pub forgive: u32,
}

pub fn line_for(cfg: &Config, p: &PlayerData, fish: &Fish) -> Line {
    let t = &cfg.typing;
    let speed = if has(p, "sardine") { 0.6 } else { 1.0 };
    let base: &Level = &t.levels[&fish.rarity];
    let grace = base.grace_seconds + if has(p, "bluegill") { 3.0 } else { 0.0 };
    let penalty = base.mistake_penalty * if has(p, "swordfish") { 0.5 } else { 1.0 };
    let text = pick(&t.text[&fish.rarity]).clone();
    // par time = grace + time to type the prompt at the level's words per minute
    let par = grace + text.chars().count() as f64 / (base.words_per_minute * 5.0 / 60.0);
    Line {
        wait: (t.min_wait + random() * (t.max_wait - t.min_wait)) * speed,
        text,
        par,
        penalty,
        forgive: if has(p, "puffer") { 1 } else { 0 },
    }
}

/// How a reel went, worked out from the server's own clock.
pub enum Reeled {
    Caught { quality: f64, clean: bool },
    Escaped,
    TooFast,
}

pub fn judge_reel(cfg: &Config, line: &Line, seconds: f64, mistakes: u32) -> Reeled {
    // Nobody types faster than about 20 characters a second (240 words a minute).
    if seconds < line.text.chars().count() as f64 / 20.0 {
        return Reeled::TooFast;
    }
    let charged = mistakes.saturating_sub(line.forgive) as f64;
    let taken = seconds + charged * line.penalty;
    let late = taken / line.par - 1.0; // 0 at par, 1 at twice par
    if late >= 1.0 {
        return Reeled::Escaped;
    }
    if late > 0.0 {
        // The browser used to roll "escapePerSecond x late" every frame. Added up
        // over the whole time past par, the chance the fish is still on is:
        let stays = (-cfg.typing.escape_per_second * line.par * late * late / 2.0).exp();
        if random() > stays {
            return Reeled::Escaped;
        }
    }
    Reeled::Caught { quality: (1.0 - taken / line.par).clamp(0.0, 1.0), clean: mistakes == 0 }
}

/// bonus (0..1) makes non-common results more likely.
pub fn pick_rarity(rows: &[(String, f64)]) -> String {
    let total: f64 = rows.iter().map(|r| r.1).sum();
    let mut roll = random() * total;
    for (rarity, weight) in rows {
        roll -= weight;
        if roll < 0.0 {
            return rarity.clone();
        }
    }
    rows[0].0.clone()
}

const ORDER: [&str; 5] = ["common", "rare", "special", "legendary", "boss"];

fn rarity_rows(cfg: &Config, allowed: impl Fn(&str) -> bool) -> Vec<(String, f64)> {
    ORDER
        .iter()
        .filter(|r| allowed(r))
        .filter_map(|r| cfg.rarity.get(*r).map(|c| (r.to_string(), c.weight)))
        .filter(|r| r.1 > 0.0)
        .collect()
}

/// The food chain decides what the hook can catch, and a worm can get lucky
/// and jump up it.
pub fn pick_fish<'a>(cfg: &'a Config, hook: &str) -> &'a Fish {
    let mut pool: Vec<&Fish> = cfg.fish.iter().filter(|f| !f.boss).collect();
    if hook == "golden" {
        pool.retain(|f| f.rarity != "common");
    } else if hook == "worm" {
        let mut roll = random();
        let jump = ["rare", "special", "legendary"].into_iter().find(|r| {
            roll -= cfg.worm_jump.get(*r).copied().unwrap_or(0.0);
            roll < 0.0
        });
        pool = match jump {
            Some(rarity) => pool.into_iter().filter(|f| f.rarity == rarity).collect(),
            None => cfg.chain["worm"].iter().filter_map(|id| cfg.fish(id)).collect(),
        };
    } else if let Some(prey) = cfg.chain.get(hook) {
        pool = prey.iter().filter_map(|id| cfg.fish(id)).collect();
    }
    let rarity = pick_rarity(&rarity_rows(cfg, |r| pool.iter().any(|f| f.rarity == r)));
    let choices: Vec<&Fish> = pool.into_iter().filter(|f| f.rarity == rarity).collect();
    *pick(&choices)
}

/// Size and shininess of a fish. Better typing (quality) makes bigger fish likelier.
pub fn roll_catch(cfg: &Config, p: &PlayerData, fish: &Fish, quality: f64) -> (f64, bool) {
    let [min, max] = fish.size;
    let size = (min + (max - min) * random().powf(2.0 - quality)).round();
    let shiny_odds = cfg.shiny_chance * if has(p, "narwhal") { 5.0 } else { 1.0 };
    (size, random() < shiny_odds)
}

/// A hat the player doesn't have yet, picked with the normal rarity odds.
pub fn roll_hat(cfg: &Config, p: &PlayerData) -> Option<String> {
    let missing: Vec<_> = cfg.hats.iter().filter(|h| !p.hats.contains(&h.id)).collect();
    if missing.is_empty() {
        return None;
    }
    let rarity = pick_rarity(&rarity_rows(cfg, |r| missing.iter().any(|h| h.rarity == r)));
    let pool: Vec<_> = missing.into_iter().filter(|h| h.rarity == rarity).collect();
    Some(pick(&pool).id.clone())
}

// ---- crew tasks: the same boat gets the same tasks all day

/// A repeatable "random" pick for this boat and day.
fn steady_pick<'a, T>(list: &'a [T], seed: &str) -> &'a T {
    let mut h: u32 = 2_166_136_261;
    for ch in seed.chars() {
        h = (h ^ ch as u32).wrapping_mul(16_777_619);
    }
    &list[h as usize % list.len()]
}

pub struct Task {
    pub title: String,
    pub note: String,
    pub target: u32,
    pub pay: f64,
    kind: TaskKind,
}

enum TaskKind {
    Species(String),
    SpecialOrBetter,
}

impl Task {
    pub fn counts(&self, fish: &Fish) -> bool {
        match &self.kind {
            TaskKind::Species(id) => &fish.id == id,
            TaskKind::SpecialOrBetter => fish.rarity == "special" || fish.rarity == "legendary",
        }
    }
}

fn bait_for(cfg: &Config, fish: &Fish) -> String {
    let mut baits: Vec<&String> = cfg.chain.iter().filter(|(_, prey)| prey.contains(&fish.id)).map(|(b, _)| b).collect();
    baits.sort();
    baits
        .into_iter()
        .take(2)
        .map(|b| if b == "worm" { "a worm".to_string() } else { cfg.fish(b).map(|f| f.name.clone()).unwrap_or_default() })
        .collect::<Vec<_>>()
        .join(" or ")
}

/// Targets grow with the crew, so a small boat can still finish them.
pub fn day_tasks(cfg: &Config, code: &str, day: &str, crew: usize) -> Vec<Task> {
    let of = |rarity: &str| cfg.fish.iter().filter(|f| f.rarity == rarity).collect::<Vec<_>>();
    let common = *steady_pick(&of("common"), &format!("{day}{code}a"));
    let rare = *steady_pick(&of("rare"), &format!("{day}{code}b"));
    let third = (crew as f64 / 3.0).ceil().max(1.0) as u32;
    vec![
        Task {
            title: format!("Catch {}", common.name),
            note: format!("hook {}", bait_for(cfg, common)),
            target: (crew as u32).max(3),
            pay: cfg.daily_tasks.common_pay,
            kind: TaskKind::Species(common.id.clone()),
        },
        Task {
            title: format!("Catch {}", rare.name),
            note: format!("hook {}", bait_for(cfg, rare)),
            target: third,
            pay: cfg.daily_tasks.rare_pay,
            kind: TaskKind::Species(rare.id.clone()),
        },
        Task {
            title: "Catch special fish or better".into(),
            note: "work up the chain".into(),
            target: third,
            pay: cfg.daily_tasks.special_pay,
            kind: TaskKind::SpecialOrBetter,
        },
    ]
}
