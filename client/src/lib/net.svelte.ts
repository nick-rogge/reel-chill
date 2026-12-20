// The one connection to the game server, and everything the screens show.
// The server decides what happens; this file just keeps `game` up to date and
// sends what the player does.
import { Sfx } from './art/sfx.js';
import { settings } from './settings';
import type { Bite, BossState, Config, CrewMember, LogEntry, Player, Species, Tasks, Weather } from './types';

const TOKEN_KEY = 'reelchill.token';
const PREFS_KEY = 'reelchill.prefs';
const TUTORIAL_KEY = 'reelchill.tutorialSeen';
export const TITLE = 'Reel Chill';

type Screen = 'connecting' | 'tutorial' | 'character' | 'playing' | 'problem';

export const game = $state({
  screen: 'connecting' as Screen,
  problem: '',
  kicked: false,
  reconnecting: false,

  you: 0,
  player: null as Player | null,
  boat: { code: '', owner: 0, style: 'classic' },
  crew: [] as CrewMember[],
  log: [] as LogEntry[],
  tasks: null as Tasks | null,
  weather: { port: null, raining: false, testRain: false } as Weather,
  weatherNote: '',
  boss: null as BossState,
  bossWord: null as string | null,
  config: null as Config | null,
  dev: false,

  status: '',
  bite: null as Bite | null,
  hook: 'worm',
  view: 'boat' as 'boat' | 'tank',
  joinError: '',
  packHat: null as string | null,
});

// Sound and music switches belong to this browser, not the account.
export const prefs = $state({ muted: false, effectsMuted: false });
try { Object.assign(prefs, JSON.parse(localStorage.getItem(PREFS_KEY) ?? '{}')); } catch {}
export const savePrefs = () => { try { localStorage.setItem(PREFS_KEY, JSON.stringify(prefs)); } catch {} };

export const tutorialSeen = () => { try { return localStorage.getItem(TUTORIAL_KEY) === '1'; } catch { return true; } };
export const markTutorialSeen = () => { try { localStorage.setItem(TUTORIAL_KEY, '1'); } catch {} };

// ---- animation state for the boat scene. Not reactive: the canvas redraws every frame anyway.

export interface Anim { state: 'idle' | 'out' | 'pull'; at: number; biting: boolean; species?: Species; shiny?: boolean }
export const lines = new Map<number, Anim>();
const clock = () => performance.now() / 1000;

// ---- small helpers the screens share

export const speciesOf = (id: string) => game.config!.fish.find(f => f.id === id)!;
export const levelOf = (xp: number) => 1 + Math.floor(Math.sqrt(xp / (game.config?.xpPerLevel ?? 25)));
export const nameOf = (m: { name: string }) => m.name || 'New sailor';
export const known = (id: string) => (game.player?.dex[id] ? speciesOf(id).name : '???');
export const boxSize = () => (game.config?.baitSpots ?? 3) + (game.player?.tank.some(f => f.id === 'crab') ? 2 : 0);

// Weight follows from length, so the biggest fish is also the heaviest.
export function weight(cm: number) {
  const pounds = 0.000027 * cm ** 3;
  return pounds >= 1 ? `${pounds.toFixed(1)} lb` : `${Math.max(0.1, pounds * 16).toFixed(1)} oz`;
}

// ---- the connection

/** A random id for this browser. It's how the server knows you until accounts exist. */
function token() {
  let t = localStorage.getItem(TOKEN_KEY);
  if (!t) {
    const bytes = crypto.getRandomValues(new Uint8Array(16));
    t = Array.from(bytes, b => b.toString(16).padStart(2, '0')).join('');
    localStorage.setItem(TOKEN_KEY, t);
  }
  return t;
}

let ws: WebSocket | null = null;
let current: string | null = null; // the boat we're on
let tries = 0;

export function send(msg: Record<string, unknown>) {
  if (ws?.readyState === WebSocket.OPEN) ws.send(JSON.stringify(msg));
}

/** Board a boat: a code to join, create for a new one, or nothing for your own. */
export function connect(opts: { boat?: string | null; create?: boolean } = {}) {
  const old = ws;
  ws = null;
  old?.close();
  const sock = new WebSocket(`${location.protocol === 'https:' ? 'wss' : 'ws'}://${location.host}/ws`);
  ws = sock;
  let welcomed = false, done = false;

  sock.onopen = () => sock.send(JSON.stringify({ type: 'hello', token: token(), boat: opts.boat ?? null, create: !!opts.create }));
  sock.onmessage = e => {
    if (sock !== ws) return;
    const msg = JSON.parse(e.data);
    if (msg.type === 'welcome') welcomed = true;
    if (msg.type === 'error') {
      done = true;
      // A bad code: stay where we were (or go to your own boat) and say why.
      game.joinError = msg.text;
      if (opts.boat || opts.create) connect({ boat: current });
      else problem(msg.text);
      return;
    }
    if (msg.type === 'kicked') {
      done = true;
      game.kicked = true;
      problem(msg.text);
      return;
    }
    handle(msg);
  };
  sock.onclose = () => {
    if (sock !== ws || done) return;
    // Lost the server: keep trying, a little slower each time.
    game.reconnecting = true;
    if (!welcomed && tries > 3 && game.screen === 'connecting') problem("Can't reach the game server. Is it running?");
    setTimeout(() => { if (sock === ws) connect({ boat: current }); }, Math.min(10, 1 + tries++) * 1000);
  };
}

function problem(text: string) {
  game.problem = text;
  game.screen = 'problem';
  document.title = TITLE;
}

function setTitle() {
  document.title = game.bite ? '🐟 Fish on! - Reel Chill' : game.boss?.phase === 'calling' ? '🌩 BOSS! - Reel Chill' : TITLE;
}

function upsert(member: CrewMember) {
  const i = game.crew.findIndex(m => m.id === member.id);
  if (i >= 0) game.crew[i] = member; else game.crew.push(member);
}

function handle(msg: any) {
  switch (msg.type) {
    case 'welcome': {
      tries = 0;
      game.reconnecting = false;
      game.kicked = false;
      game.you = msg.you;
      game.player = msg.player;
      game.boat = msg.boat;
      game.crew = msg.crew;
      game.log = msg.log;
      game.tasks = msg.tasks;
      game.weather = msg.weather;
      game.boss = msg.boss;
      game.config = msg.config;
      game.dev = msg.dev;
      game.bite = null;
      game.bossWord = null;
      game.status = '';
      current = msg.boat.code;
      history.replaceState(null, '', `?boat=${current}`); // a link to this boat, ready to share
      lines.clear();
      for (const m of msg.crew as CrewMember[]) {
        if (m.state !== 'idle') lines.set(m.id, { state: 'out', at: clock() - 10, biting: m.state === 'biting' });
      }
      if (!game.player!.hats.includes(game.player!.wearing ?? '')) game.player!.wearing = null;
      if (game.screen !== 'playing') game.screen = !tutorialSeen() ? 'tutorial' : !msg.player.name ? 'character' : 'playing';
      setTitle();
      break;
    }
    case 'player': game.player = msg.player; break;
    case 'crew_join': upsert(msg.member); break;
    case 'crew_update': upsert(msg.member); break;
    case 'crew_leave':
      game.crew = game.crew.filter(m => m.id !== msg.id);
      lines.delete(msg.id);
      break;
    case 'status': game.status = msg.text; break;
    case 'cast':
      lines.set(msg.id, { state: 'out', at: clock(), biting: false });
      Sfx.cast(msg.id === game.you ? 1 : settings.crewCastVolume);
      break;
    case 'biting': {
      const line = lines.get(msg.id);
      if (line) line.biting = true;
      break;
    }
    case 'bite':
      game.bite = { text: msg.text, rarity: msg.rarity, par: msg.par, penalty: msg.penalty, forgive: msg.forgive, at: Date.now() };
      game.status = `A ${msg.rarity} fish is on! Type to reel it in.`;
      game.view = 'boat'; // the typing box is up there, and the clock is running
      Sfx.ding();
      setTitle();
      break;
    case 'line_end':
      if (lines.get(msg.id)?.state === 'out') lines.set(msg.id, { state: 'idle', at: clock(), biting: false });
      if (msg.id === game.you) { game.bite = null; setTitle(); }
      break;
    case 'catch': {
      const entry: LogEntry = msg.entry;
      game.log.unshift(entry);
      game.log.length = Math.min(game.log.length, 200);
      const species = speciesOf(entry.fish);
      if (!species.boss) lines.set(entry.player, { state: 'pull', at: clock(), biting: false, species, shiny: entry.shiny });
      break;
    }
    case 'tasks': game.tasks = msg.tasks; break;
    case 'weather': game.weather = msg.weather; game.weatherNote = ''; break;
    case 'weather_error': game.weatherNote = msg.text; break;
    case 'boss': {
      const was = game.boss?.phase;
      game.boss = msg.boss;
      if (msg.boss?.phase === 'calling' && was !== 'calling') Sfx.ding();
      setTitle();
      break;
    }
    case 'boss_word': game.bossWord = msg.word; break;
    case 'boss_end':
      game.bossWord = null;
      game.status = msg.text;
      break;
    case 'pack': game.packHat = msg.hat; break;
  }
}
