// Music: every track plays once in a random order, then they are reshuffled.
// Browsers only allow sound after a click or key press.
import { settings } from './settings';
import { prefs } from './net.svelte';

let queue: string[] = [], lastTrack: string | null = null;
function nextTrack() {
  if (!queue.length) {
    queue = [...settings.tracks];
    for (let i = queue.length - 1; i > 0; i--) {
      const j = Math.floor(Math.random() * (i + 1));
      [queue[i], queue[j]] = [queue[j], queue[i]];
    }
    // never the same song twice in a row, even across a reshuffle
    if (queue.length > 1 && queue[0] === lastTrack) queue.push(queue.shift()!);
  }
  return (lastTrack = queue.shift()!);
}

const music = new Audio(nextTrack());
music.volume = settings.musicVolume;
let gap: ReturnType<typeof setTimeout> | null = null; // set during the quiet break between plays
music.onended = () => {
  gap = setTimeout(() => {
    gap = null;
    music.src = nextTrack();
    syncMusic();
  }, settings.musicGapSeconds * 1000);
};

export function syncMusic() {
  if (prefs.muted) music.pause();
  else if (music.paused && gap === null) music.play().catch(() => {});
}
for (const type of ['click', 'keydown']) addEventListener(type, syncMusic);
