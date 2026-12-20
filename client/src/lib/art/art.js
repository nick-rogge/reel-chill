import { FISH_ART } from './fishart.js';

export const Art = (() => {
  const load = src => { const img = new Image(); img.src = src; return img; };
  const layers = {};
  for (const n of ['base', 'body', 'shade', 'light']) layers[n] = load(`/assets/blob_${n}.png`);
  const hats = new Image(); hats.src = '/assets/hats.png';

  // every fish is drawn centered in a box this size; the boss needs a much bigger one
  const box28 = species => species.boss ? [64, 26] : [28, 19];

  // Draws a fish with its box's top left corner at x, y. wag (-1, 0, 1) moves the
  // tail. Shiny fish use their second palette and shimmer as time passes.
  function fish(ctx, x, y, species, shiny, wag = 0, time = performance.now() / 1000) {
    const art = FISH_ART[species.id];
    const width = Math.max(...art.map(row => row.length));
    const [boxW, boxH] = box28(species);
    const left = x + Math.floor((boxW - width) / 2), top = y + Math.floor((boxH - art.length) / 2);
    if (species.still) wag = 0;
    const [body, fin, belly, stripe] = shiny ? species.shiny : species.color;
    const colors = { b: body, f: fin, l: belly, s: stripe, w: '#fff', k: '#02183a', y: '#fff27a' };
    const filled = (i, j) => (art[j]?.[i] ?? '.') !== '.';
    const lift = i => (i < 6 ? wag : 0);
    // flat color -> light along the top edge, shade along the underside (like the hats)
    const tone = (hex, to, amount) => {
      const part = (h, i) => parseInt(h.slice(i, i + 2), 16);
      return `rgb(${[1, 3, 5].map(i => Math.round(part(hex, i) * (1 - amount) + part(to, i) * amount)).join(',')})`;
    };
    const shade = (ch, i, j) => {
      const color = colors[ch];
      if (ch === 'h') return tone(body, '#ffffff', 0.75);
      if (!'blfs'.includes(ch)) return color;
      if (!filled(i, j + 1)) return tone(color, '#02183a', 0.35);
      if (!filled(i, j + 2)) return tone(color, '#02183a', 0.18);
      if (!filled(i, j - 1)) return tone(color, '#ffffff', 0.45);
      if (ch === 'b' && !filled(i, j - 2)) return tone(color, '#ffffff', 0.22);
      return color;
    };

    ctx.fillStyle = '#02183a';
    for (let j = -1; j <= art.length; j++) {
      for (let i = -1; i <= width; i++) {
        if (!filled(i, j) && (filled(i - 1, j) || filled(i + 1, j) || filled(i, j - 1) || filled(i, j + 1))) {
          ctx.fillRect(left + i, top + j + lift(i), 1, 1);
        }
      }
    }
    // a second outline row underneath gives the same chunky base the hats have
    ctx.fillStyle = '#02183a';
    art.forEach((row, j) => [...row].forEach((ch, i) => {
      if (ch !== '.' && !filled(i, j + 1) && i >= 6) ctx.fillRect(left + i, top + j + 2 + lift(i), 1, 1);
    }));
    art.forEach((row, j) => [...row].forEach((ch, i) => {
      if (ch === '.') return;
      ctx.fillStyle = shade(ch, i, j);
      ctx.fillRect(left + i, top + j + lift(i), 1, 1);
    }));
    // shinies give off the same drifting particles as the legendary hats
    if (shiny) particles(ctx, SHINY_STYLE[species.id] || 'legendary_2', x + 2, y, time);
  }

  const SHINY_STYLE = { // which legendary hat's particles each shiny borrows
    sardine: 'legendary_2', bluegill: 'legendary_5', clownfish: 'legendary_1', catfish: 'legendary_3',
    puffer: 'legendary_5', angelfish: 'legendary_4', seahorse: 'legendary_1', angler: 'legendary_6',
    swordfish: 'legendary_5', hammerhead: 'legendary_2',
  };

  // Hat ids match the sheet: one row per rarity, in your reference order.
  const hatList = [['common', 8], ['rare', 8], ['special', 5], ['legendary', 6]]
    .flatMap(([rarity, count], row) =>
      Array.from({ length: count }, (_, col) => ({ id: `${rarity}_${col + 1}`, rarity, row, col })));

  // What drifts off each legendary hat: colors, and how far it travels up (+) or down (-).
  const PARTICLES = {
    legendary_1: { colors: ['#35c8c8', '#8affd8'], rise: 9, sway: 2 },   // bubbles
    legendary_2: { colors: ['#e8a800', '#ffe35a'], rise: 5, sway: 1 },   // sparkles
    legendary_3: { colors: ['#2f8fd0', '#8fc8f8'], rise: -10, sway: 0 }, // rain
    legendary_4: { colors: ['#3f9a3a', '#5ac8f0'], rise: 7, sway: 3 },   // leaves and drops
    legendary_5: { colors: ['#8a50e0', '#f0b840'], rise: 4, sway: 3 },   // stardust
    legendary_6: { colors: ['#f0521e', '#ffb020'], rise: 11, sway: 1 },  // embers
  };

  function particles(ctx, id, x, y, time) {
    const p = PARTICLES[id];
    if (!p) return;
    for (let i = 0; i < 7; i++) {
      const life = (time * 0.7 + i * 0.143) % 1;
      if (life > 0.85) continue;
      const px = x + 2 + (i * 8) % 20 + Math.round(Math.sin(life * 6 + i) * p.sway);
      const py = y + (p.rise > 0 ? 8 : 3) - Math.round(life * p.rise);
      const size = life < 0.4 && i % 2 ? 2 : 1;
      ctx.fillStyle = p.colors[i % p.colors.length];
      ctx.fillRect(px, py, size, size);
    }
  }

  // Pass a time (in seconds) to animate the particles on legendary hats.
  function hat(ctx, id, x, y, time) {
    const h = hatList.find(h => h.id === id);
    if (!h) return;
    ctx.drawImage(hats, h.col * 32, h.row * 32, 32, 32, x, y, 32, 32);
    if (time !== undefined) particles(ctx, id, x, y, time);
  }

  const mix = (a, b, t) => a.map((v, i) => Math.round(v * (1 - t) + b[i] * t));
  const rgb = c => `rgb(${c.join(',')})`;

  // Builds the sprite sheet in the player's color. Very dark colors are
  // lightened so the eyes and mouth stay visible. This only draws (never reads
  // pixels), so it also works when index.html is opened by double-click.
  const tinted = new Map();
  function sheet(hex) {
    if (tinted.has(hex)) return tinted.get(hex);
    let body = [1, 3, 5].map(i => parseInt(hex.slice(i, i + 2), 16));
    const brightness = c => 0.3 * c[0] + 0.59 * c[1] + 0.11 * c[2];
    while (brightness(body) < 80) body = mix(body, [255, 255, 255], 0.1);
    const colors = { body, shade: mix(body, [2, 24, 58], 0.3), light: mix(body, [255, 255, 255], 0.7) };

    const out = document.createElement('canvas');
    out.width = 128; out.height = 32;
    const ctx = out.getContext('2d');
    ctx.drawImage(layers.base, 0, 0);
    for (const [name, color] of Object.entries(colors)) {
      const part = document.createElement('canvas');
      part.width = 128; part.height = 32;
      const p = part.getContext('2d');
      p.drawImage(layers[name], 0, 0);
      p.globalCompositeOperation = 'source-in';
      p.fillStyle = rgb(color);
      p.fillRect(0, 0, 128, 32);
      ctx.drawImage(part, 0, 0);
    }
    if (tinted.size > 50) tinted.clear(); // dragging the picker makes many colors
    tinted.set(hex, out);
    return out;
  }

  const ROD_REST = Math.atan2(-18, 8); // radians; how the rod is normally held

  // Draws the rod from the hand at the given angle and returns where its tip is.
  function rod(ctx, x, y, angle) {
    const hx = x + 20, hy = y + 24;
    const points = [];
    for (let r = -3; r <= 20; r += 0.5) {
      points.push([Math.round(hx + Math.cos(angle) * r), Math.round(hy + Math.sin(angle) * r)]);
    }
    ctx.fillStyle = '#02183a';
    for (const [px, py] of points) { ctx.fillRect(px - 1, py, 3, 1); ctx.fillRect(px, py - 1, 1, 3); }
    ctx.fillStyle = '#b07034';
    for (const [px, py] of points) ctx.fillRect(px, py, 1, 1);
    const [tx, ty] = points[points.length - 1];
    return { x: tx, y: ty };
  }

  // Frames: normal, squash, normal, blink
  function fisher(ctx, x, y, time, hatId, color, angle = ROD_REST) {
    const tip = rod(ctx, x, y, angle); // behind the body, so it can swing back
    const t = time % 1.2;
    const frame = t < 0.35 ? 0 : t < 0.7 ? 1 : t < 1.05 ? 2 : 3;
    ctx.drawImage(sheet(color), frame * 32, 0, 32, 32, x, y, 32, 32);
    hat(ctx, hatId, x, y + (frame === 1 ? 1 : 0), time);
    return tip;
  }

  // A tiny pixel alphabet, only the letters the logo and pack need.
  const GLYPHS = {
    A: ['01110', '11011', '11011', '11111', '11011', '11011', '11011'],
    C: ['01111', '11000', '11000', '11000', '11000', '11000', '01111'],
    E: ['11111', '11000', '11000', '11110', '11000', '11000', '11111'],
    H: ['11011', '11011', '11011', '11111', '11011', '11011', '11011'],
    I: ['11111', '00100', '00100', '00100', '00100', '00100', '11111'],
    K: ['11011', '11011', '11110', '11100', '11110', '11011', '11011'],
    L: ['11000', '11000', '11000', '11000', '11000', '11000', '11111'],
    P: ['11110', '11011', '11011', '11110', '11000', '11000', '11000'],
    R: ['11110', '11011', '11011', '11110', '11110', '11011', '11011'],
    T: ['11111', '00100', '00100', '00100', '00100', '00100', '00100'],
  };
  const box = (ctx, color, x, y, w, h) => { ctx.fillStyle = color; ctx.fillRect(x, y, w, h); };
  const textWidth = text => [...text].reduce((w, ch) => w + (ch === ' ' ? 4 : 6), -1);

  // Outlined in navy, with the character's highlight, body and shade colors.
  function text(ctx, value, x, y, colors = ['#cdfdff', '#42ecf8', '#0ea5d0']) {
    const each = paint => {
      let left = x;
      for (const ch of value) {
        (GLYPHS[ch] || []).forEach((row, j) => [...row].forEach((bit, i) => bit === '1' && paint(left + i, y + j, j)));
        left += ch === ' ' ? 4 : 6;
      }
    };
    each((px, py) => box(ctx, '#02183a', px - 1, py - 1, 3, 3));
    each((px, py) => box(ctx, '#02183a', px - 1, py + 1, 3, 2)); // chunky bottom edge
    each((px, py, row) => box(ctx, colors[row < 2 ? 0 : row < 5 ? 1 : 2], px, py, 1, 1));
  }

  function logo(ctx) {
    text(ctx, 'REEL CHILL', 2, 2);
    const x = textWidth('REEL CHILL') + 8; // a bobber on the end
    box(ctx, '#7886a0', x, 0, 1, 3);
    box(ctx, '#02183a', x - 3, 3, 7, 8);
    box(ctx, '#e23b3b', x - 2, 4, 5, 3);
    box(ctx, '#f5faff', x - 2, 7, 5, 3);
  }

  const LOOK = { //            frame      shine      sky        pips
    common:    { frame: '#9fb4c8', shine: '#dfe6f2', sky: '#eef6fb', pips: 1 },
    rare:      { frame: '#2f8fd0', shine: '#8fc8f8', sky: '#d6efff', pips: 2 },
    special:   { frame: '#9a5ae0', shine: '#d0b0ff', sky: '#efe4ff', pips: 3 },
    legendary: { frame: '#f7c81e', shine: '#fff2a0', sky: '#fff3c4', pips: 4 },
  };

  // The card shape: navy outline with stepped corners, then a colored frame.
  function cardShape(ctx, frame, shine) {
    ctx.clearRect(0, 0, 32, 44);
    box(ctx, '#02183a', 2, 0, 28, 44); box(ctx, '#02183a', 1, 1, 30, 42); box(ctx, '#02183a', 0, 2, 32, 40);
    box(ctx, frame, 2, 1, 28, 42); box(ctx, frame, 1, 2, 30, 40);
    box(ctx, shine, 2, 1, 28, 1); box(ctx, shine, 1, 2, 1, 38);
    box(ctx, '#02183a', 3, 3, 26, 38);
  }

  function card(ctx, id, time) {
    const h = hatList.find(h => h.id === id);
    const look = LOOK[h.rarity];
    cardShape(ctx, look.frame, look.shine);
    ctx.save();
    ctx.beginPath(); ctx.rect(4, 4, 24, 36); ctx.clip();
    box(ctx, look.sky, 4, 4, 24, 36);
    for (let x = 4; x < 28; x++) { // the same little waves as the boat
      const y = 25 + Math.round(Math.sin(x / 2.5 + (time || 0) * 2));
      box(ctx, '#2f8fd0', x, y, 1, 1);
      box(ctx, '#9fe4f5', x, y + 1, 1, 6);
    }
    box(ctx, '#02183a', 4, 33, 24, 1);
    box(ctx, '#14406b', 4, 34, 24, 6);
    for (let i = 0; i < look.pips; i++) {
      const x = 16 - look.pips * 3 + i * 6 + 2;
      box(ctx, look.frame, x, 36, 3, 1); box(ctx, look.frame, x + 1, 35, 1, 3);
    }
    hat(ctx, id, 5, 10, time);
    if (time !== undefined && (h.rarity === 'special' || h.rarity === 'legendary')) {
      const sweep = Math.floor((time * 30) % 90) - 30; // a glint crossing the card
      ctx.fillStyle = 'rgba(255,255,255,.65)';
      for (let y = 4; y < 33; y++) ctx.fillRect(sweep + Math.floor((33 - y) / 2), y, 2, 1);
    }
    ctx.restore();
  }

  // A card you haven't found yet.
  function cardBack(ctx, rarity) {
    const look = LOOK[rarity];
    cardShape(ctx, look.frame, look.shine);
    box(ctx, '#14406b', 4, 4, 24, 36);
    for (let y = 6; y < 38; y += 6) {
      for (let x = 5 + (y % 12 ? 0 : 4); x < 25; x += 8) { box(ctx, '#1d5a8f', x, y, 3, 1); box(ctx, '#1d5a8f', x + 3, y + 1, 2, 1); }
    }
    const mark = ['01110', '11011', '00011', '00110', '00100', '00000', '00100'];
    mark.forEach((row, j) => [...row].forEach((bit, i) => bit === '1' && box(ctx, look.shine, 11 + i * 2, 15 + j * 2, 2, 2)));
  }

  // The hat pack, drawn in two pieces so the top can tear off.
  function pack(top, body) {
    for (let x = 0; x < 40; x += 4) { box(top, '#02183a', x, 1, 4, 9); box(top, '#02183a', x + 1, 0, 2, 1); box(top, '#0ea5d0', x + 1, 1, 2, 8); box(top, '#42ecf8', x, 3, 4, 6); }
    box(top, '#02183a', 0, 9, 40, 1);
    box(body, '#02183a', 0, 0, 40, 46);
    box(body, '#42ecf8', 1, 1, 38, 44);
    box(body, '#cdfdff', 2, 1, 2, 42); box(body, '#0ea5d0', 36, 1, 3, 44);
    text(body, 'HAT', 12, 5, ['#fff2a0', '#f7c81e', '#c9860c']);
    text(body, 'PACK', 8, 16, ['#fff2a0', '#f7c81e', '#c9860c']);
    for (let x = 1; x < 39; x++) {
      const y = 36 + Math.round(Math.sin(x / 3) * 1.5);
      box(body, '#cdfdff', x, y, 1, 1); box(body, '#2f8fd0', x, y + 1, 1, 44 - y);
    }
    hat(body, 'common_1', 9, 19); // a hat bobbing on the water
  }

  const ready = Promise.all([...Object.values(layers), hats].map(i => i.decode().catch(() => {})));
  return { box: box28, fish, hat, fisher, hatList, ready, ROD_REST, logo, card, cardBack, pack };
})();
