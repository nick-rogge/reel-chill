import { settings } from '../settings';

// Sound effects, generated in the browser so there are no audio files to manage.
// settings.effectsVolume sets how loud they all are.
export const Sfx = (() => {
  let ctx = null, noise = null, muted = false;

  function audio() {
    if (muted) return null;
    if (!ctx) {
      ctx = new AudioContext();
      noise = ctx.createBuffer(1, ctx.sampleRate, ctx.sampleRate);
      const data = noise.getChannelData(0);
      for (let i = 0; i < data.length; i++) data[i] = Math.random() * 2 - 1;
    }
    if (ctx.state === 'suspended') ctx.resume();
    return ctx;
  }

  // A burst of filtered noise whose pitch slides from one frequency to another.
  function burst(at, seconds, from, to, level, q = 1) {
    const source = ctx.createBufferSource(), filter = ctx.createBiquadFilter(), gain = ctx.createGain();
    source.buffer = noise;
    filter.type = 'bandpass';
    filter.Q.value = q;
    filter.frequency.setValueAtTime(from, at);
    filter.frequency.exponentialRampToValueAtTime(to, at + seconds);
    gain.gain.setValueAtTime(0.0001, at);
    gain.gain.exponentialRampToValueAtTime(Math.max(0.0002, level * settings.effectsVolume), at + seconds * 0.3);
    gain.gain.exponentialRampToValueAtTime(0.0001, at + seconds);
    source.connect(filter).connect(gain).connect(ctx.destination);
    source.start(at, Math.random() * 0.5, seconds);
  }

  const click = (at, level) => burst(at, 0.025, 3200, 2400, level, 6); // one notch of the reel

  return {
    setMuted(value) { muted = value; if (ctx) value ? ctx.suspend() : ctx.resume(); },
    // whoosh as the rod whips forward, then a plop when the bobber lands
    cast(volume = 1) {
      if (!audio()) return;
      const now = ctx.currentTime;
      burst(now + 0.4, 0.4, 500, 2600, 0.35 * volume, 1.5);
      // the splash: a low plop, a spray of water, then a couple of droplets
      burst(now + 1.15, 0.16, 700, 150, 0.9 * volume, 3);
      burst(now + 1.16, 0.45, 4500, 900, 0.55 * volume, 0.7);
      burst(now + 1.42, 0.07, 1500, 2600, 0.25 * volume, 8);
      burst(now + 1.52, 0.06, 1900, 3200, 0.18 * volume, 8);
    },
    // fish on: a bright two-note chime that rings out
    ding() {
      if (!audio()) return;
      for (const [delay, pitch] of [[0, 1047], [0.13, 1568]]) { // C6 then G6
        for (const [overtone, level] of [[1, 0.5], [2.76, 0.12]]) { // the second gives a bell shimmer
          const at = ctx.currentTime + delay, tone = ctx.createOscillator(), gain = ctx.createGain();
          tone.frequency.value = pitch * overtone;
          gain.gain.setValueAtTime(0.0001, at);
          gain.gain.exponentialRampToValueAtTime(Math.max(0.0002, level * settings.effectsVolume), at + 0.01);
          gain.gain.exponentialRampToValueAtTime(0.0001, at + 1.4 / overtone);
          tone.connect(gain).connect(ctx.destination);
          tone.start(at);
          tone.stop(at + 1.5);
        }
      }
    },
    rip() { if (audio()) burst(ctx.currentTime, 0.35, 1200, 5200, 0.6, 0.8); },
    // a short, dull double note: that key was wrong
    oops() {
      if (!audio()) return;
      for (const [delay, pitch] of [[0, 330], [0.07, 247]]) {
        const at = ctx.currentTime + delay, tone = ctx.createOscillator(), gain = ctx.createGain();
        tone.type = 'triangle';
        tone.frequency.value = pitch;
        gain.gain.setValueAtTime(Math.max(0.0002, 0.5 * settings.effectsVolume), at);
        gain.gain.exponentialRampToValueAtTime(0.0001, at + 0.14);
        tone.connect(gain).connect(ctx.destination);
        tone.start(at);
        tone.stop(at + 0.15);
      }
    },
    tick() { if (audio()) click(ctx.currentTime, 0.4); },
  };
})();
