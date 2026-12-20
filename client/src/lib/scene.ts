// The boat, drawn in pixels: ten seats, everyone's rods and lines, the water and
// the rain. Moved from your friend's game.js; now it draws real crew members.
// @ts-nocheck
import { Art } from './art/art.js';
import type { Anim } from './net.svelte';

// Scene layout, in art pixels. The hull has room for SEATS players.
export const SEATS = 10, DECK = 46, YOUR_SEAT = 9; // you always sit at the bow
export const W = 304, H = 80;
export const seatX = (i: number) => 24 + i * 23;

// Casting: wind the rod back, whip it forward, let the bobber fly and splash.
// Pulling up: yank the rod back and swing the fish out of the water.
const CAST = { back: 0.4, release: 0.55, land: 1.15 }; // seconds
export const PULL = { yank: 0.3, up: 0.9, end: 1.7 };

export interface Angler { seat: number; yours: boolean; color: string; hat: string | null; anim?: Anim }

export function drawScene(scene: CanvasRenderingContext2D, time: number, crew: Angler[], raining: boolean) {
  const rect = (color, x, y, w, h) => { scene.fillStyle = color; scene.fillRect(x, y, w, h); };

  // angler: { state: 'idle' | 'out' | 'pull', since, species, shiny, biting }
  function rodAngle({ state, since: t }) {
    const rest = Art.ROD_REST, behind = -2.3, forward = -0.5;
    const ease = (from, to, k) => from + (to - from) * (1 - (1 - k) * (1 - k));
    if (state === 'out') {
      if (t < CAST.back) return ease(rest, behind, t / CAST.back);
      if (t < CAST.release) return ease(behind, forward, (t - CAST.back) / (CAST.release - CAST.back));
      if (t < CAST.land) return ease(forward, rest, (t - CAST.release) / (CAST.land - CAST.release));
    }
    if (state === 'pull') {
      if (t < PULL.yank) return ease(rest, -1.9, t / PULL.yank);
      if (t < PULL.up) return -1.9;
      return ease(-1.9, rest, (t - PULL.up) / (PULL.end - PULL.up));
    }
    return rest;
  }

  function splashAt(x, y, t) { // t runs from 0 to 1
    if (t < 0 || t >= 1) return;
    for (const [dx, h] of [[-6, 6], [-3, 10], [3, 9], [6, 5]]) {
      rect('#2f8fd0', Math.round(x + dx * (0.4 + t)), Math.round(y - Math.sin(t * Math.PI) * h), 2, 2);
    }
  }

  // part is 'string' (the line), 'low' (only the stretch below the deck) or 'end'
  // (bobber, fish and splashes). Other players' lines go behind everyone's faces,
  // then the low stretch is drawn again over the boat so you can follow it down.
  function drawLine(angler, tip, seat, target, part) {
    const { state, since, biting } = angler;
    const tipX = tip.x + 1, tipY = tip.y + 1;
    const bob = Math.round(Math.sin(time * 1.5 + seat.x));
    const flying = state === 'out' && since >= CAST.release && since < CAST.land;
    const floating = state === 'out' && since >= CAST.land;
    let x = tipX, y = tipY + (state === 'out' ? 6 : 14); // hanging from the tip
    let sag = 1; // how much the line droops
    if (flying) {
      const k = (since - CAST.release) / (CAST.land - CAST.release);
      x = Math.round(tipX + (target.x - tipX) * k);
      y = Math.round(tipY + (target.y - tipY) * k - Math.sin(k * Math.PI) * 22);
    } else if (floating) {
      x = target.x;
      y = target.y + (biting ? (Math.floor(time * 10) % 2) * 3 : bob);
      sag = 2;
    } else if (state === 'pull') {
      const k = Math.min(1, since / PULL.up);
      x = Math.round(target.x + (seat.x + 16 - target.x) * k);
      y = Math.round(target.y + (seat.y - 8 - target.y) * k - Math.sin(k * Math.PI) * 14);
      splashAt(target.x, target.y + 1, since / 0.5);
    }
    if (part !== 'end') {
      for (let i = 0; i <= 80; i++) {
        const t = i / 80;
        const lineY = Math.round(tipY + (y - tipY) * t ** sag);
        if (part === 'low' && lineY < DECK) continue;
        rect('#7886a0', Math.round(tipX + (x - tipX) * t), lineY, 1, 1);
      }
      return;
    }
    if (state === 'pull') { // the catch, wriggling on the end of the line
      Art.fish(scene, x - 20, y - 9 + Math.floor(time * 12) % 2, angler.species, angler.shiny);
      return;
    }
    rect('#02183a', x - 2, y - 1, 5, 5); rect('#e23b3b', x - 1, y, 3, 2); rect('#f5faff', x - 1, y + 2, 3, 1);
    if (floating) { // rings around the bobber
      const r = 3 + Math.floor((time * (biting ? 14 : 4)) % 7);
      rect('#2f8fd0', x - r - 2, y + 4, 3, 1); rect('#2f8fd0', x + r, y + 4, 3, 1);
    }
    if (state === 'out') splashAt(x, target.y + 1, (since - CAST.land) / 0.4);
    if (biting && floating) { rect('#e8a000', x, y - 14, 2, 6); rect('#e8a000', x, y - 6, 2, 2); }
  }

  function stateOf(anim?: Anim) {
    if (!anim) return { state: 'idle', since: 0 };
    const since = time - anim.at;
    if (anim.state === 'pull' && since >= PULL.end) return { state: 'idle', since: 0 };
    return { ...anim, since, biting: anim.state === 'out' && anim.biting && since >= CAST.land };
  }

  rect('#fff', 0, 0, W, H);
  const bob = Math.round(Math.sin(time * 1.5));
  const deck = DECK + bob, water = DECK + 12;
  // work out who is sitting where and what they are doing
  const anglers = [];
  for (let i = 0; i < SEATS; i++) {
    const person = crew.find(c => c.seat === i);
    if (!person) {
      rect('#02183a', seatX(i) + 4, deck - 5, 13, 5); // empty stool
      rect('#b07034', seatX(i) + 5, deck - 4, 11, 2);
      continue;
    }
    const angler = stateOf(person.anim);
    const yours = person.yours;
    const seat = { x: seatX(i) - 1, y: deck - 30 };
    const angle = rodAngle(angler);
    // same sum Art.fisher uses for the end of the rod
    const tip = { x: Math.round(seat.x + 20 + Math.cos(angle) * 20), y: Math.round(seat.y + 24 + Math.sin(angle) * 20) };
    // you cast off the bow; everyone else casts over the side
    const target = yours ? { x: 288, y: water - 1 } : { x: tip.x + 5, y: water + 6 };
    const hidden = !yours && angler.state === 'idle'; // no loose bobbers in faces
    anglers.push({ yours, color: person.color, hat: person.hat, seat, angle, hidden, t: yours ? time : time + i * 0.27, args: [angler, tip, seat, target] });
  }

  for (const a of anglers) if (!a.yours && !a.hidden) drawLine(...a.args, 'string');
  // left to right, so each body covers the rod to its left
  for (const a of anglers) Art.fisher(scene, a.seat.x, a.seat.y, a.t, a.hat, a.color, a.angle);

  for (let row = 0; row < 16; row++) {
    const inset = Math.floor(row * row / 9);
    rect('#02183a', 16 + inset, deck + row, 248 - inset * 2, 1);
    if (row > 0 && row < 15) rect(row < 3 ? '#e0a860' : row % 4 ? '#b07034' : '#6e3f22', 17 + inset, deck + row, 246 - inset * 2, 1);
  }

  // water in front of the hull: a moving surface, then drifting ripples
  for (let x = 4; x < 300; x++) {
    const y = water + Math.round(Math.sin(x / 7 + time * 2) * 1.2);
    rect('#2f8fd0', x, y, 1, 1);
    rect('#9fe4f5', x, y + 1, 1, x < 8 || x > 295 ? 2 : 7);
  }
  for (let i = 0; i < 16; i++) {
    const x = 8 + Math.round((i * 53 + time * (i % 2 ? 5 : -4) + 2880000) % 280);
    rect(i % 3 ? '#2f8fd0' : '#fff', x, water + 3 + (i * 7) % 5, 6, 1);
    if (i % 3 === 0) rect('#9fe4f5', x, water + 12 + (i % 4), 9, 1);
  }
  // splashes hopping off the hull
  for (let i = 0; i < 6; i++) {
    const t = (time * 0.8 + i * 0.37) % 1;
    if (t > 0.6) continue;
    const x = [20, 62, 118, 170, 222, 262][i], y = water - Math.round(Math.sin(t / 0.6 * Math.PI) * 4);
    rect('#2f8fd0', x - Math.round(t * 6), y, 1, 1);
    rect('#2f8fd0', x + Math.round(t * 6), y, 1, 1);
  }

  if (raining) { // clouds and rain
    for (let i = 0; i < 5; i++) {
      const x = Math.round((i * 67 + time * 3) % 340) - 30;
      rect('#9aa8bc', x, 2, 26, 4); rect('#9aa8bc', x + 5, 0, 14, 2); rect('#c4ccd8', x + 2, 2, 20, 1);
    }
    for (let i = 0; i < 60; i++) {
      const y = 8 + Math.floor((i * 17 + time * 90) % 66);
      rect('#4fa8d8', (i * 53) % 300 + 2 - Math.floor(y / 8), y, 1, 3);
    }
  }

  for (const a of anglers) {
    if (a.hidden) continue;
    drawLine(...a.args, a.yours ? 'string' : 'low');
    drawLine(...a.args, 'end');
  }
}

/**
 * Where each person sits on YOUR screen. You're always at the bow; whoever the
 * server put at the bow sits in your seat instead.
 */
export function displaySeat(serverSeat: number, yourServerSeat: number, isYou: boolean) {
  if (isYou) return YOUR_SEAT;
  return serverSeat === YOUR_SEAT ? yourServerSeat : serverSeat;
}
