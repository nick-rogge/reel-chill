import { Art } from './art.js';

// The aquarium below deck: a few wooden planks and open water fading into the
// white page, swimming fish, and a name label you see by hovering one.
export const Aquarium = (() => {
  const W = 304, H = 172;
  const TANK = { x: 30, y: 20, w: 244, h: 124 }; // the water
  const WALL = 26;

  // A steady random number (0..1) from a fish's key, so each swims its own way.
  function seeded(key, salt) {
    let h = salt * 2654435761;
    for (const ch of key) h = Math.imul(h ^ ch.charCodeAt(0), 16777619);
    return ((h >>> 0) % 1000) / 1000;
  }

  // Where a fish is at a given time: back and forth, gently bobbing.
  function position(key, time, scale) {
    const range = TANK.w - 28 * scale - 4;
    const k = (time * (0.035 + seeded(key, 1) * 0.05) + seeded(key, 2) * 2) % 2;
    const x = TANK.x + 2 + (k < 1 ? k : 2 - k) * range;
    const room = TANK.h - 18 * scale - 16;
    const y = TANK.y + 6 + seeded(key, 3) * room + Math.sin(time * (0.8 + seeded(key, 4)) + seeded(key, 5) * 6) * 3;
    return { x: Math.round(x), y: Math.round(y), left: k >= 1 };
  }

  function background(ctx, time) {
    const rect = (color, x, y, w, h) => { ctx.fillStyle = color; ctx.fillRect(x, y, w, h); };
    const { x: tx, y: ty, w, h } = TANK;
    const bottom = ty + h;
    rect('#fff', 0, 0, W, H);

    // water and sand, held between the two walls
    rect('#e4f8fd', tx, ty, w, 26);
    rect('#d0f3fb', tx, ty + 26, w, 40);
    rect('#bfeefa', tx, ty + 66, w, h - 73);
    for (let x = tx; x < tx + w; x++) rect('#2f8fd0', x, ty + Math.round(Math.sin(x / 7 + time * 2) * 1.2), 1, 2);
    rect('#e8c88a', tx, bottom - 7, w, 7);
    for (let i = 0; i < 26; i++) rect(i % 2 ? '#c9a05a' : '#fff2c8', tx + (i * 37) % (w - 2), bottom - 6 + (i * 5) % 5, 2, 1);

    // wooden walls on both sides and the plank floor
    const planks = (x, y, width, height, step) => {
      for (let row = 0; row * step < height; row++) {
        const top = y + row * step, tall = Math.min(step, height - row * step);
        rect(row % 2 ? '#8a5430' : '#b07034', x, top, width, tall);
        rect('#e0a860', x, top, width, 1);
        rect('#6e3f22', x, top + tall - 1, width, 1);
      }
    };
    for (const x of [tx - WALL, tx + w]) {
      planks(x, ty - 12, WALL, bottom - ty + 12, 9);
      for (let y = ty - 8; y < bottom - 4; y += 9) rect('#3f2414', x + (x < tx ? WALL - 5 : 3), y, 2, 2); // nails
    }
    rect('#02183a', tx - 1, ty - 12, 1, bottom - ty + 12);
    rect('#02183a', tx + w, ty - 12, 1, bottom - ty + 12);
    planks(tx - WALL, bottom, w + WALL * 2, 18, 9);
    rect('#02183a', tx - WALL, bottom, w + WALL * 2, 1);
    for (let x = tx + 20; x < tx + w; x += 62) { rect('#6e3f22', x, bottom + 1, 1, 8); rect('#6e3f22', x - 31, bottom + 10, 1, 8); }

    // Fine pixel fade into the page: an ordered dither along the outer edges.
    const DITHER = [0, 8, 2, 10, 12, 4, 14, 6, 3, 11, 1, 9, 15, 7, 13, 5];
    const left = tx - WALL, right = tx + w + WALL, top = ty - 12, low = bottom + 18;
    for (let y = top; y < low; y++) {
      for (let x = left; x < right; x++) {
        const side = Math.min(x - left, right - 1 - x) / 20;
        const edge = Math.min(side, x < tx || x >= tx + w ? (y - top) / 16 : 1, (low - y) / 9);
        if (edge < 1 && DITHER[(y % 4) * 4 + (x % 4)] / 16 >= edge) rect('#fff', x, y, 1, 1);
      }
    }

    // a few weeds and bubbles
    for (let i = 0; i < 5; i++) {
      const base = tx + [14, 24, 108, 214, 228][i], height = 14 + (i * 11) % 22;
      for (let j = 0; j < height; j++) {
        const sway = Math.round(Math.sin(time * 1.3 + i + j / 6) * (j / height) * 4);
        rect(i % 2 ? '#3f9a3a' : '#2f7a4a', base + sway, bottom - 7 - j, 2, 1);
        if (j % 6 === 3) rect('#6ac84a', base + sway + (j % 12 < 6 ? 2 : -2), bottom - 7 - j, 2, 1);
      }
    }
    for (let i = 0; i < 7; i++) {
      const y = bottom - 10 - ((time * (8 + (i % 4) * 3) + i * 29) % (h - 16));
      const x = tx + 10 + (i * 71) % (w - 20) + Math.round(Math.sin(time * 2 + i) * 2);
      rect('#2f8fd0', x, Math.round(y), 2, 2);
      rect('#fff', x, Math.round(y), 1, 1);
    }
  }

  // fish: [{ key, species, shiny, size, name, by, mine }]
  function draw(ctx, labels, fish, time) {
    background(ctx, time);
    const stamp = document.createElement('canvas');
    stamp.width = 30;
    stamp.height = 22;
    const s = stamp.getContext('2d');
    const seen = new Set();

    for (const f of fish) {
      const scale = f.size >= 180 ? 2 : 1; // the giants look big
      const at = position(f.key, time, scale);
      s.clearRect(0, 0, 30, 22);
      Art.fish(s, 1, 1, f.species, f.shiny, Math.round(Math.sin(time * 7 + seeded(f.key, 6) * 6)), time);
      ctx.save();
      ctx.imageSmoothingEnabled = false;
      ctx.translate(at.x + (at.left ? 29 * scale : -scale), at.y - scale);
      ctx.scale(at.left ? -scale : scale, scale);
      ctx.drawImage(stamp, 0, 0);
      ctx.restore();

      seen.add(f.key);
      let label = labels.querySelector(`[data-key="${f.key}"]`);
      if (!label) {
        label = document.createElement('div');
        label.dataset.key = f.key;
        label.append(document.createElement('span'));
        label.firstChild.append(document.createElement('b'), document.createElement('small'));
        labels.append(label);
      }
      label.className = f.mine ? 'tag mine' : 'tag';
      label.style.left = `${at.x / W * 100}%`;
      label.style.top = `${at.y / H * 100}%`;
      label.style.width = `${28 * scale / W * 100}%`;
      label.style.height = `${18 * scale / H * 100}%`;
      const [name, by] = label.firstChild.children;
      const title = f.name || 'Unnamed';
      if (name.textContent !== title) name.textContent = title;
      if (by.textContent !== `caught by ${f.by}`) by.textContent = `caught by ${f.by}`;
    }
    for (const label of [...labels.children]) if (!seen.has(label.dataset.key)) label.remove();
  }

  return { draw };
})();
