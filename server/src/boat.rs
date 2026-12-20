// One boat in memory: who is aboard, their lines in the water, the crew tasks
// and the boss. Every rule that touches coins or fish runs here, on the server,
// so nobody can give themselves coins by editing the page.
use crate::config::Config;
use crate::data::*;
use crate::rules::{self, Reeled};
use serde::Deserialize;
use serde_json::{Value, json};
use std::collections::HashMap;
use std::time::Instant;
use tokio::sync::mpsc::UnboundedSender;

/// Everything a browser can ask the server to do.
#[derive(Deserialize)]
#[serde(tag = "type", rename_all = "snake_case")]
pub enum ClientMsg {
    Hello { token: String, boat: Option<String>, #[serde(default)] create: bool },
    Profile { name: String, color: String },
    Cast { hook: String },
    Reel { typed: String, mistakes: u32 },
    GiveUp,
    Sell,
    Bait,
    Keep,
    TankSell { key: String },
    TankName { key: String, name: String },
    Pack,
    Wear { hat: Option<String> },
    Port { city: String },
    BossJoin,
    BossWord { word: String, typos: u32 },
    BossQuit,
    TestRain { on: bool },
}

/// Things that need a timer or the internet. The connection code runs these
/// and calls back into the boat when they finish.
pub enum Effect {
    Bite { player: i64, line: u64, after: f64 },
    Timeout { player: i64, line: u64, after: f64 },
    BossExpire { id: u64, after: f64 },
    BossTicks { id: u64 },
    Surface { after: f64 },
    FindPort { city: String },
    CheckWeather,
}

pub struct ActiveLine {
    pub id: u64,
    pub fish: String,
    pub hook: String,
    pub rules: rules::Line,
    pub bite_at: Option<Instant>,
}

pub struct Member {
    pub conn: u64,
    pub tx: UnboundedSender<String>,
    pub player: PlayerData,
    pub seat: usize,
    pub line: Option<ActiveLine>,
    pub dirty: bool,
    /// The word to type while fighting the boss.
    pub boss_word: Option<String>,
}

impl Member {
    pub fn send(&self, msg: Value) {
        let _ = self.tx.send(msg.to_string());
    }
    fn status(&self, text: impl Into<String>) {
        self.send(json!({ "type": "status", "text": text.into() }));
    }
    fn send_player(&self) {
        self.send(json!({ "type": "player", "player": self.player }));
    }
}

pub enum BossPhase {
    Calling,
    Fighting { stamina: f64, ends: Instant, last: Instant },
}

pub struct Boss {
    pub id: u64,
    pub phase: BossPhase,
}

pub struct Boat {
    pub code: String,
    pub owner: i64,
    pub style: String,
    pub data: BoatData,
    pub dirty: bool,
    pub members: HashMap<i64, Member>,
    pub boss: Option<Boss>,
    pub raining: bool,
    pub test_rain: bool,
    pub weather_at: Option<Instant>,
    /// Set when the boat is saved and dropped from memory; anyone still trying
    /// to board it loads it fresh instead.
    pub closed: bool,
    next_id: u64,
}

const LOG_SIZE: usize = 100;

impl Boat {
    pub fn new(code: String, owner: i64, style: String, data: BoatData) -> Boat {
        Boat {
            code,
            owner,
            style,
            data,
            dirty: false,
            members: HashMap::new(),
            boss: None,
            raining: false,
            test_rain: false,
            weather_at: None,
            closed: false,
            next_id: 1,
        }
    }

    fn id(&mut self) -> u64 {
        self.next_id += 1;
        self.next_id
    }

    pub fn broadcast(&self, msg: Value) {
        let text = msg.to_string();
        for m in self.members.values() {
            let _ = m.tx.send(text.clone());
        }
    }

    fn status_all(&self, text: &str) {
        self.broadcast(json!({ "type": "status", "text": text }));
    }

    pub fn member_view(&self, pid: i64) -> Value {
        let m = &self.members[&pid];
        let state = match &m.line {
            None => "idle",
            Some(l) if l.bite_at.is_some() => "biting",
            Some(_) => "out",
        };
        let p = &m.player;
        json!({
            "id": pid, "seat": m.seat, "name": p.name, "color": p.color, "hat": p.wearing,
            "xp": p.xp, "biggest": p.biggest, "tank": p.tank, "state": state,
        })
    }

    /// Tell everyone aboard that this person's name plate, hat, tank or level changed.
    fn crew_update(&self, pid: i64) {
        self.broadcast(json!({ "type": "crew_update", "member": self.member_view(pid) }));
    }

    fn after_change(&mut self, pid: i64) {
        if let Some(m) = self.members.get_mut(&pid) {
            m.dirty = true;
            m.send_player();
        }
        self.crew_update(pid);
    }

    // ---- boarding

    pub fn free_seat(&self, seats: usize) -> Option<usize> {
        (0..seats).find(|s| !self.members.values().any(|m| m.seat == *s))
    }

    pub fn add(&mut self, pid: i64, conn: u64, tx: UnboundedSender<String>, mut player: PlayerData, seat: usize) {
        player.last_boat = Some(self.code.clone());
        self.members.insert(pid, Member { conn, tx, player, seat, line: None, dirty: true, boss_word: None });
        let msg = json!({ "type": "crew_join", "member": self.member_view(pid) }).to_string();
        for (id, m) in &self.members {
            if *id != pid {
                let _ = m.tx.send(msg.clone());
            }
        }
    }

    pub fn welcome(&mut self, cfg: &Config, pid: i64, client_cfg: &Value, dev: bool) {
        let crew: Vec<Value> = self.members.keys().map(|id| self.member_view(*id)).collect();
        let tasks = self.tasks_view(cfg);
        let m = &self.members[&pid];
        m.send(json!({
            "type": "welcome",
            "you": pid,
            "player": m.player,
            "boat": { "code": self.code, "owner": self.owner, "style": self.style },
            "crew": crew,
            "log": self.data.log,
            "tasks": tasks,
            "weather": self.weather_view(),
            "boss": self.boss_view(),
            "config": client_cfg,
            "dev": dev,
        }));
    }

    /// Someone left (or opened the game in another tab). Returns their progress
    /// so it can be saved.
    pub fn remove(&mut self, cfg: &Config, pid: i64, conn: Option<u64>) -> Option<PlayerData> {
        if conn.is_some_and(|c| self.members.get(&pid).is_none_or(|m| m.conn != c)) {
            return None; // already replaced by a newer connection
        }
        let m = self.members.remove(&pid)?;
        self.broadcast(json!({ "type": "crew_leave", "id": pid }));
        if m.boss_word.is_some() && !self.members.values().any(|m| m.boss_word.is_some()) {
            self.boss_end(cfg, false);
        }
        self.broadcast_tasks(cfg);
        Some(m.player)
    }

    pub fn handle(&mut self, cfg: &Config, pid: i64, msg: ClientMsg, dev: bool) -> Vec<Effect> {
        match msg {
            ClientMsg::Hello { .. } => {}
            ClientMsg::Profile { name, color } => self.profile(pid, name, color),
            ClientMsg::Cast { hook } => return self.cast(cfg, pid, hook),
            ClientMsg::Reel { typed, mistakes } => self.reel(cfg, pid, typed, mistakes),
            ClientMsg::GiveUp => self.escape(cfg, pid, None),
            ClientMsg::Sell => self.sell(pid),
            ClientMsg::Bait => self.bait(cfg, pid),
            ClientMsg::Keep => self.keep(cfg, pid),
            ClientMsg::TankSell { key } => self.tank_sell(pid, key),
            ClientMsg::TankName { key, name } => self.tank_name(pid, key, name),
            ClientMsg::Pack => self.pack(cfg, pid),
            ClientMsg::Wear { hat } => self.wear(pid, hat),
            ClientMsg::Port { city } => return self.set_port(pid, city),
            ClientMsg::BossJoin => return self.boss_join(cfg, pid, dev),
            ClientMsg::BossWord { word, typos } => self.boss_word(cfg, pid, word, typos),
            ClientMsg::BossQuit => self.boss_quit(cfg, pid),
            ClientMsg::TestRain { on } if dev => return self.test_rain(on),
            ClientMsg::TestRain { .. } => {}
        }
        vec![]
    }

    fn profile(&mut self, pid: i64, name: String, color: String) {
        let Some(m) = self.members.get_mut(&pid) else { return };
        let name: String = name.trim().chars().take(16).collect();
        let valid_color = color.len() == 7 && color.starts_with('#') && color[1..].chars().all(|c| c.is_ascii_hexdigit());
        if name.is_empty() || !valid_color {
            return m.status("Pick a name and a color.");
        }
        m.player.name = name;
        m.player.color = color.to_lowercase();
        self.after_change(pid);
    }

    // ---- fishing

    fn cast(&mut self, cfg: &Config, pid: i64, hook: String) -> Vec<Effect> {
        let id = self.id();
        let Some(m) = self.members.get_mut(&pid) else { return vec![] };
        if m.line.is_some() || m.boss_word.is_some() {
            return vec![];
        }
        if m.player.name.is_empty() {
            m.status("Pick a name first.");
            return vec![];
        }
        if m.player.pending.is_some() {
            m.status("First sell your catch or put it in the aquarium.");
            return vec![];
        }
        match hook.as_str() {
            "worm" => {}
            "golden" if m.player.golden > 0 => m.player.golden -= 1,
            _ => match m.player.bait_box.iter().position(|b| *b == hook) {
                Some(i) => {
                    m.player.bait_box.remove(i); // it's on the line now
                }
                None => {
                    m.status("You don't have that bait any more.");
                    m.send_player();
                    return vec![];
                }
            },
        }
        let fish = rules::pick_fish(cfg, &hook);
        let line = rules::line_for(cfg, &m.player, fish);
        let wait = line.wait;
        m.line = Some(ActiveLine { id, fish: fish.id.clone(), hook, rules: line, bite_at: None });
        m.status("Line is out. Carry on with your work; this tab will tell you.");
        self.after_change(pid);
        self.broadcast(json!({ "type": "cast", "id": pid }));
        vec![Effect::Bite { player: pid, line: id, after: wait }]
    }

    pub fn bite(&mut self, cfg: &Config, pid: i64, line_id: u64) -> Vec<Effect> {
        let Some(m) = self.members.get_mut(&pid) else { return vec![] };
        let Some(line) = m.line.as_mut().filter(|l| l.id == line_id && l.bite_at.is_none()) else { return vec![] };
        line.bite_at = Some(Instant::now());
        let rarity = cfg.fish(&line.fish).map(|f| f.rarity.clone()).unwrap_or_default();
        let r = &line.rules;
        let after = r.par * 2.0 + 5.0; // a little longer than the browser's own bar, for slow networks
        let msg = json!({
            "type": "bite", "text": r.text, "rarity": rarity, "par": r.par,
            "penalty": r.penalty, "forgive": r.forgive,
        });
        m.send(msg);
        self.broadcast(json!({ "type": "biting", "id": pid }));
        vec![Effect::Timeout { player: pid, line: line_id, after }]
    }

    pub fn timeout(&mut self, cfg: &Config, pid: i64, line_id: u64) {
        let on = self.members.get(&pid).and_then(|m| m.line.as_ref()).is_some_and(|l| l.id == line_id);
        if on {
            self.escape(cfg, pid, None);
        }
    }

    fn reel(&mut self, cfg: &Config, pid: i64, typed: String, mistakes: u32) {
        let crew = self.members.len();
        let Some(m) = self.members.get_mut(&pid) else { return };
        let Some(line) = &m.line else { return };
        let Some(bite_at) = line.bite_at else { return };
        if typed != line.rules.text {
            return m.status("That doesn't match the words. Keep typing!");
        }
        match rules::judge_reel(cfg, &line.rules, bite_at.elapsed().as_secs_f64(), mistakes) {
            Reeled::Caught { quality, clean } => {
                let line = m.line.take().unwrap();
                self.broadcast(json!({ "type": "line_end", "id": pid }));
                self.land(cfg, pid, &line.fish, quality, clean, &line.hook, crew);
            }
            Reeled::Escaped => self.escape(cfg, pid, None),
            Reeled::TooFast => self.escape(cfg, pid, Some("That was faster than anyone can type, so it got away.")),
        }
    }

    /// The fish got away (too slow, gave up, or left the screen).
    fn escape(&mut self, cfg: &Config, pid: i64, why: Option<&str>) {
        let Some(m) = self.members.get_mut(&pid) else { return };
        let Some(line) = m.line.take() else { return };
        let bait = line.hook != "worm" && line.hook != "golden";
        let name = cfg.fish(&line.hook).map(|f| f.name.clone()).unwrap_or_default();
        let text = if bait && rules::has(&m.player, "angler") {
            m.player.bait_box.push(line.hook.clone());
            "It swam away, but your angler perk saved the bait.".to_string()
        } else if bait {
            format!("It swam away with your {name}.")
        } else {
            "It swam away.".to_string()
        };
        m.status(why.map(str::to_string).unwrap_or(text));
        self.after_change(pid);
        self.broadcast(json!({ "type": "line_end", "id": pid }));
    }

    #[allow(clippy::too_many_arguments)]
    fn land(&mut self, cfg: &Config, pid: i64, fish_id: &str, quality: f64, clean: bool, hook: &str, crew: usize) {
        let Some(fish) = cfg.fish(fish_id) else { return };
        let Some(m) = self.members.get_mut(&pid) else { return };
        let p = &mut m.player;
        let (size, shiny) = rules::roll_catch(cfg, p, fish, quality);
        let price = rules::price_of(cfg, &fish.rarity, shiny);
        let clean_bonus = if clean {
            rules::round(price * cfg.clean_catch_bonus * if rules::has(p, "angelfish") { 2.0 } else { 1.0 })
        } else {
            0.0
        };
        let sale = 1.0 + if rules::has(p, "goldfish") { 0.25 } else { 0.0 } + if rules::has(p, "hammerhead") { 0.5 } else { 0.0 };
        let bonus = rules::crew_bonus(cfg, crew);
        let value = rules::round((price + clean_bonus) * sale + bonus);

        let entry = p.dex.entry(fish.id.clone()).or_default();
        let record = size > entry.best && entry.count > 0;
        entry.count += 1;
        entry.best = entry.best.max(size);
        entry.shiny |= shiny;
        p.xp += price;
        if p.biggest.as_ref().is_none_or(|b| size > b.size) {
            p.biggest = Some(Biggest { id: fish.id.clone(), size, shiny });
        }
        p.pending = Some(Pending { id: fish.id.clone(), size, shiny, value });

        let mut bonuses = vec![];
        if clean_bonus > 0.0 {
            bonuses.push(format!("{clean_bonus} for a clean catch"));
        }
        bonuses.push(format!("{bonus} crew bonus"));
        let jumped = hook == "worm" && fish.rarity != "common";
        let entry = LogEntry { player: pid, name: p.name.clone(), fish: fish.id.clone(), size, shiny, value, at: now_ms() };
        m.status(format!(
            "{}{} Includes {}.{}",
            if jumped { "Lucky worm! You jumped up the chain. " } else { "" },
            if clean { "Clean catch!" } else { "You caught it!" },
            bonuses.join(", "),
            if record { " New record!" } else { "" },
        ));
        self.after_change(pid);
        self.add_log(entry);
        self.record_task(cfg, fish);
    }

    fn add_log(&mut self, entry: LogEntry) {
        self.broadcast(json!({ "type": "catch", "entry": entry }));
        self.data.log.insert(0, entry);
        self.data.log.truncate(LOG_SIZE);
        self.dirty = true;
    }

    // ---- what to do with a fresh catch

    fn sell(&mut self, pid: i64) {
        let Some(m) = self.members.get_mut(&pid) else { return };
        let Some(p) = m.player.pending.take() else { return };
        m.player.coins = rules::round(m.player.coins + p.value);
        m.status(format!("Sold for {} coins.", p.value));
        self.after_change(pid);
    }

    fn bait(&mut self, cfg: &Config, pid: i64) {
        let Some(m) = self.members.get_mut(&pid) else { return };
        let Some(p) = m.player.pending.clone() else { return };
        if !cfg.chain.contains_key(&p.id) || m.player.bait_box.len() >= rules::box_size(cfg, &m.player) {
            return;
        }
        m.player.bait_box.push(p.id.clone());
        m.player.pending = None;
        let name = cfg.fish(&p.id).map(|f| f.name.as_str()).unwrap_or("It");
        m.status(format!("{name} is ready on your hook."));
        self.after_change(pid);
    }

    fn keep(&mut self, cfg: &Config, pid: i64) {
        let Some(m) = self.members.get_mut(&pid) else { return };
        let Some(p) = m.player.pending.clone() else { return };
        if m.player.tank.len() >= cfg.tank_slots {
            return;
        }
        let key = format!("{pid}-{}", m.player.next_key);
        m.player.next_key += 1;
        let by = m.player.name.clone();
        m.player.tank.push(TankFish { key, id: p.id, size: p.size, shiny: p.shiny, value: p.value, name: String::new(), by });
        m.player.pending = None;
        m.status("It is swimming in the aquarium.");
        self.after_change(pid);
    }

    fn tank_sell(&mut self, pid: i64, key: String) {
        let Some(m) = self.members.get_mut(&pid) else { return };
        if m.line.is_some() {
            return m.status("Reel in before you swap tank fish.");
        }
        let Some(i) = m.player.tank.iter().position(|f| f.key == key) else { return };
        let fish = m.player.tank.remove(i);
        m.player.coins = rules::round(m.player.coins + fish.value);
        self.after_change(pid);
    }

    fn tank_name(&mut self, pid: i64, key: String, name: String) {
        let Some(m) = self.members.get_mut(&pid) else { return };
        let Some(fish) = m.player.tank.iter_mut().find(|f| f.key == key) else { return };
        fish.name = name.trim().chars().take(16).collect();
        self.after_change(pid);
    }

    fn pack(&mut self, cfg: &Config, pid: i64) {
        let Some(m) = self.members.get_mut(&pid) else { return };
        if m.player.coins < cfg.pack_price {
            return m.status("Not enough coins for a hat pack.");
        }
        let Some(hat) = rules::roll_hat(cfg, &m.player) else { return m.status("You have every hat!") };
        // the hat is yours right away; the animation just reveals it
        m.player.coins = rules::round(m.player.coins - cfg.pack_price);
        m.player.hats.push(hat.clone());
        m.player.wearing = Some(hat.clone());
        m.send(json!({ "type": "pack", "hat": hat }));
        self.after_change(pid);
    }

    fn wear(&mut self, pid: i64, hat: Option<String>) {
        let Some(m) = self.members.get_mut(&pid) else { return };
        if hat.as_ref().is_some_and(|h| !m.player.hats.contains(h)) {
            return;
        }
        m.player.wearing = hat;
        self.after_change(pid);
    }

    // ---- crew tasks

    fn refresh_tasks(&mut self) {
        let (day, week) = (today(), monday());
        if self.data.tasks.day != day {
            self.data.tasks = DayTasks { day, ..Default::default() };
            self.dirty = true;
        }
        if self.data.week.key != week {
            self.data.week = WeekTasks { key: week, ..Default::default() };
            self.dirty = true;
        }
    }

    pub fn tasks_view(&mut self, cfg: &Config) -> Value {
        self.refresh_tasks();
        let t = &self.data.tasks;
        let daily: Vec<Value> = rules::day_tasks(cfg, &self.code, &t.day, self.members.len().max(1))
            .iter()
            .enumerate()
            .map(|(i, task)| {
                json!({
                    "title": task.title, "note": task.note, "reward": format!("{} coins + golden lure", task.pay),
                    "count": if t.paid[i] { task.target } else { t.done[i].min(task.target) },
                    "target": task.target, "done": t.paid[i],
                })
            })
            .collect();
        let w = &self.data.week;
        let target = cfg.weekly_species;
        json!({
            "daily": daily,
            "weekly": {
                "title": format!("Fill the logbook: {target} different fish"), "reward": "Legendary hat",
                "count": w.seen.len().min(target), "target": target, "done": w.paid,
                "note": "try different branches of the chain",
            },
        })
    }

    pub fn broadcast_tasks(&mut self, cfg: &Config) {
        let tasks = self.tasks_view(cfg);
        self.broadcast(json!({ "type": "tasks", "tasks": tasks }));
    }

    /// Everyone's catches count, and everyone aboard is paid when a task is done.
    fn record_task(&mut self, cfg: &Config, fish: &crate::config::Fish) {
        self.refresh_tasks();
        self.dirty = true;
        let crew = self.members.len().max(1);
        let ids: Vec<i64> = self.members.keys().copied().collect();

        let w = &mut self.data.week;
        if !w.seen.contains(&fish.id) {
            w.seen.push(fish.id.clone());
        }
        if !w.paid && w.seen.len() >= cfg.weekly_species {
            w.paid = true;
            for id in &ids {
                let m = self.members.get_mut(id).unwrap();
                let missing: Vec<_> = cfg.hats.iter().filter(|h| h.rarity == "legendary" && !m.player.hats.contains(&h.id)).collect();
                if missing.is_empty() {
                    m.player.coins = rules::round(m.player.coins + cfg.weekly_fallback_coins);
                    m.status(format!("Weekly task done! You got {} coins.", cfg.weekly_fallback_coins));
                } else {
                    m.player.hats.push(rules::pick(&missing).id.clone());
                    m.status("Weekly task done! A legendary hat is waiting under Hats.");
                }
            }
            for id in &ids {
                self.after_change(*id);
            }
        }

        let tasks = rules::day_tasks(cfg, &self.code, &self.data.tasks.day, crew);
        for (i, task) in tasks.iter().enumerate() {
            let t = &mut self.data.tasks;
            if t.paid[i] || !task.counts(fish) {
                continue;
            }
            t.done[i] += 1;
            if t.done[i] < task.target {
                continue;
            }
            t.paid[i] = true;
            for id in &ids {
                let m = self.members.get_mut(id).unwrap();
                m.player.coins = rules::round(m.player.coins + task.pay);
                m.player.golden += 1;
                m.status(format!("Crew task done: {}! You got {} coins and a golden lure.", task.title, task.pay));
            }
            for id in &ids {
                self.after_change(*id);
            }
        }
        self.broadcast_tasks(cfg);
    }

    // ---- weather and the boss

    pub fn weather_view(&self) -> Value {
        json!({
            "port": self.data.port.as_ref().map(|p| p.name.clone()),
            "raining": self.raining, "testRain": self.test_rain,
        })
    }

    pub fn broadcast_weather(&self) {
        self.broadcast(json!({ "type": "weather", "weather": self.weather_view() }));
    }

    fn set_port(&mut self, pid: i64, city: String) -> Vec<Effect> {
        let Some(m) = self.members.get(&pid) else { return vec![] };
        if pid != self.owner {
            m.status("Only the boat's owner can set its home port.");
            return vec![];
        }
        let city: String = city.trim().chars().take(40).collect();
        if city.is_empty() {
            return vec![];
        }
        vec![Effect::FindPort { city }]
    }

    pub fn port_found(&mut self, port: Result<Port, String>) -> Vec<Effect> {
        match port {
            Ok(port) => {
                self.data.port = Some(port);
                self.dirty = true;
                self.broadcast_weather();
                vec![Effect::CheckWeather]
            }
            Err(e) => {
                if let Some(m) = self.members.get(&self.owner) {
                    m.send(json!({ "type": "weather_error", "text": e }));
                }
                vec![]
            }
        }
    }

    pub fn weather_result(&mut self, raining: bool) {
        self.raining = raining;
        self.weather_at = Some(Instant::now());
        self.broadcast_weather();
    }

    /// Once a minute while it rains: maybe the boss surfaces (at most once a day).
    pub fn boss_chance(&mut self, cfg: &Config) -> Vec<Effect> {
        let wet = self.raining || self.test_rain;
        if wet && self.boss.is_none() && self.data.boss_day != today() && rules::random() < cfg.boss.chance {
            return self.surface(cfg);
        }
        vec![]
    }

    pub fn boss_view(&self) -> Value {
        match &self.boss {
            None => Value::Null,
            Some(Boss { phase: BossPhase::Calling, .. }) => json!({ "phase": "calling" }),
            Some(Boss { phase: BossPhase::Fighting { stamina, ends, .. }, .. }) => json!({
                "phase": "fighting", "stamina": stamina,
                "left": ends.saturating_duration_since(Instant::now()).as_secs_f64(),
                "fighters": self.members.values().filter(|m| m.boss_word.is_some()).count(),
            }),
        }
    }

    pub fn surface(&mut self, cfg: &Config) -> Vec<Effect> {
        if self.boss.is_some() {
            return vec![];
        }
        let id = self.id();
        self.data.boss_day = today();
        self.dirty = true;
        self.boss = Some(Boss { id, phase: BossPhase::Calling });
        self.broadcast(json!({ "type": "boss", "boss": self.boss_view() }));
        vec![Effect::BossExpire { id, after: cfg.boss.wait_to_join as f64 }]
    }

    pub fn boss_expire(&mut self, id: u64) {
        if matches!(&self.boss, Some(Boss { id: b, phase: BossPhase::Calling }) if *b == id) {
            self.boss = None;
            self.broadcast(json!({ "type": "boss", "boss": null }));
            self.status_all("The Leviathan slipped back into the deep.");
        }
    }

    fn test_rain(&mut self, on: bool) -> Vec<Effect> {
        self.test_rain = on;
        self.broadcast_weather();
        if on {
            return vec![Effect::Surface { after: 4.0 }];
        }
        if matches!(&self.boss, Some(Boss { phase: BossPhase::Calling, .. })) {
            self.boss = None;
            self.broadcast(json!({ "type": "boss", "boss": null }));
        }
        vec![]
    }

    fn new_word(cfg: &Config, old: Option<&String>) -> String {
        let words: Vec<&String> = cfg.boss.words.iter().filter(|w| Some(*w) != old).collect();
        (*rules::pick(&words)).clone()
    }

    fn boss_join(&mut self, cfg: &Config, pid: i64, dev: bool) -> Vec<Effect> {
        let need = if dev { 1 } else { cfg.boss.min_crew };
        let crew = self.members.len();
        let Some(boss) = &mut self.boss else { return vec![] };
        let Some(m) = self.members.get_mut(&pid) else { return vec![] };
        if crew < need {
            m.status(format!("It takes at least {need} people aboard to fight this."));
            return vec![];
        }
        let mut effects = vec![];
        if let BossPhase::Calling = boss.phase {
            let now = Instant::now();
            let ends = now + std::time::Duration::from_secs_f64(cfg.boss.fight_seconds);
            boss.phase = BossPhase::Fighting { stamina: 100.0, ends, last: now };
            effects.push(Effect::BossTicks { id: boss.id });
        }
        // drop your own line to help
        let had_line = m.line.take().is_some();
        let word = Self::new_word(cfg, None);
        m.boss_word = Some(word.clone());
        m.send(json!({ "type": "boss_word", "word": word }));
        if had_line {
            self.after_change(pid);
            self.broadcast(json!({ "type": "line_end", "id": pid }));
        }
        self.broadcast(json!({ "type": "boss", "boss": self.boss_view() }));
        effects
    }

    fn boss_word(&mut self, cfg: &Config, pid: i64, word: String, typos: u32) {
        let Some(Boss { phase: BossPhase::Fighting { stamina, .. }, .. }) = &mut self.boss else { return };
        let Some(m) = self.members.get_mut(&pid) else { return };
        if m.boss_word.as_ref() != Some(&word) {
            return;
        }
        *stamina = (*stamina + typos as f64 * cfg.boss.typo_heal).min(100.0) - cfg.boss.damage_per_word;
        let next = Self::new_word(cfg, Some(&word));
        m.boss_word = Some(next.clone());
        m.send(json!({ "type": "boss_word", "word": next }));
    }

    fn boss_quit(&mut self, cfg: &Config, pid: i64) {
        let Some(m) = self.members.get_mut(&pid) else { return };
        if m.boss_word.take().is_none() {
            return;
        }
        m.send(json!({ "type": "boss_end", "won": false, "text": "You let go of the line." }));
        if !self.members.values().any(|m| m.boss_word.is_some()) {
            self.boss_end(cfg, false);
        }
    }

    /// Runs a few times a second during the fight. Returns false once it's over.
    pub fn boss_tick(&mut self, cfg: &Config, id: u64) -> bool {
        let crew = self.members.len();
        let Some(Boss { id: b, phase: BossPhase::Fighting { stamina, ends, last } }) = &mut self.boss else { return false };
        if *b != id {
            return false;
        }
        let now = Instant::now();
        // everyone else aboard helps a little, even if they aren't typing
        *stamina -= (crew.saturating_sub(1)) as f64 * cfg.boss.crew_damage * (now - *last).as_secs_f64();
        *last = now;
        let (won, lost) = (*stamina <= 0.0, now >= *ends);
        if won || lost {
            self.boss_end(cfg, won);
            return false;
        }
        self.broadcast(json!({ "type": "boss", "boss": self.boss_view() }));
        true
    }

    fn boss_end(&mut self, cfg: &Config, won: bool) {
        if self.boss.take().is_none() {
            return;
        }
        let fighters: Vec<i64> = self.members.iter().filter(|(_, m)| m.boss_word.is_some()).map(|(id, _)| *id).collect();
        let Some(species) = cfg.fish.iter().find(|f| f.boss) else { return };
        let mut text = "The line snapped. The Leviathan got away.".to_string();
        for id in &fighters {
            let m = self.members.get_mut(id).unwrap();
            m.boss_word = None;
            if !won {
                continue;
            }
            let p = &mut m.player;
            let (size, shiny) = rules::roll_catch(cfg, p, species, 0.0);
            let value = rules::price_of(cfg, "boss", shiny);
            let e = p.dex.entry(species.id.clone()).or_default();
            e.count += 1;
            e.best = e.best.max(size);
            e.shiny |= shiny;
            p.xp += value;
            p.coins = rules::round(p.coins + value);
            if p.biggest.as_ref().is_none_or(|b| size > b.size) {
                p.biggest = Some(Biggest { id: species.id.clone(), size, shiny });
            }
            text = format!("The crew landed {}! Everyone who pulled gets {value} coins.", species.name);
            let entry = LogEntry { player: *id, name: p.name.clone(), fish: species.id.clone(), size, shiny, value, at: now_ms() };
            self.add_log(entry);
        }
        for id in &fighters {
            self.after_change(*id);
        }
        self.broadcast(json!({ "type": "boss", "boss": null }));
        self.broadcast(json!({ "type": "boss_end", "won": won, "text": text }));
    }
}
