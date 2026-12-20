// The shapes of what the server sends. They match server/src/data.rs and boat.rs.

export type Rarity = 'common' | 'rare' | 'special' | 'legendary' | 'boss';

export interface Species {
  id: string;
  name: string;
  rarity: Rarity;
  size: [number, number];
  still?: boolean;
  boss?: boolean;
  color: string[];
  shiny: string[];
}

export interface Config {
  xpPerLevel: number;
  boss: { minCrew: number; fightSeconds: number; typoHeal: number };
  chain: Record<string, string[]>;
  baitSpots: number;
  perks: Record<string, string>;
  tankSlots: number;
  rarity: Record<string, { weight: number; price: number }>;
  shinyPriceMultiplier: number;
  packPrice: number;
  fish: Species[];
  boatSeats: number;
  hats: { id: string; rarity: Rarity }[];
}

export interface Biggest { id: string; size: number; shiny: boolean }

export interface TankFish {
  key: string;
  id: string;
  size: number;
  shiny: boolean;
  value: number;
  name: string;
  by: string;
}

export interface Player {
  name: string;
  color: string;
  coins: number;
  xp: number;
  dex: Record<string, { count: number; best: number; shiny: boolean }>;
  hats: string[];
  wearing: string | null;
  biggest: Biggest | null;
  tank: TankFish[];
  pending: { id: string; size: number; shiny: boolean; value: number } | null;
  box: string[];
  golden: number;
}

export interface CrewMember {
  id: number;
  seat: number;
  name: string;
  color: string;
  hat: string | null;
  xp: number;
  biggest: Biggest | null;
  tank: TankFish[];
  state: 'idle' | 'out' | 'biting';
}

export interface LogEntry {
  player: number;
  name: string;
  fish: string;
  size: number;
  shiny: boolean;
  value: number;
  at: number;
}

export interface TaskRow {
  title: string;
  note: string;
  reward: string;
  count: number;
  target: number;
  done: boolean;
}

export interface Tasks { daily: TaskRow[]; weekly: TaskRow }

export interface Weather { port: string | null; raining: boolean; testRain: boolean }

export type BossState =
  | null
  | { phase: 'calling' }
  | { phase: 'fighting'; stamina: number; left: number; fighters: number };

/** A fish on your line, waiting for you to type. */
export interface Bite {
  text: string;
  rarity: Rarity;
  par: number;
  penalty: number;
  forgive: number;
  at: number; // when it arrived, Date.now()
}
