<!-- How to play: a practice catch on a simple screen. Nothing here counts or is
     saved (except that you've seen it), and the practice fish can't get away. -->
<script lang="ts">
  import { onMount } from 'svelte';
  import FishArt from './FishArt.svelte';
  import { Art } from '../lib/art/art.js';
  import { Sfx } from '../lib/art/sfx.js';
  import { game, markTutorialSeen } from '../lib/net.svelte';

  const WORDS = 'salty net';
  type Step = 'start' | 'waiting' | 'biting' | 'caught' | 'done';
  let step = $state<Step>('start');
  let choice = $state<'sell' | 'bait' | 'keep' | null>(null);
  let value = $state('');
  let input = $state<HTMLInputElement>();
  let canvas: HTMLCanvasElement;
  let bittenAt = 0, timer = 0;
  let bar = $state(100);

  const fish = $derived(game.config!.fish[0]);
  const right = $derived.by(() => { let n = 0; while (n < value.length && value[n] === WORDS[n]) n++; return n; });

  const TEXT: Record<Step, [string, string]> = {
    start: ['1 of 4 · Cast', 'Press Cast to put your line in the water.'],
    waiting: ['1 of 4 · Wait', 'In the real game, carry on with your work. The tab will say "Fish on!" when something bites.'],
    biting: ['2 of 4 · Reel it in', "Type the words exactly. The bar is the fish's patience, and typos drain it faster."],
    caught: ['3 of 4 · Sell or keep', ''],
    done: ['4 of 4 · Make it yours', ''],
  };
  const text = $derived(
    step === 'caught' ? `You caught a ${fish.name}! Sell it for coins, save it as bait for something bigger, or keep it in your tank for a perk. Try one.`
      : step === 'done' ? `${{ sell: 'Coins buy hats.', bait: 'Hook it to catch something bigger. Lose that fish and the bait is gone too.',
        keep: 'Tank fish give you perks, and you can name and sell them.' }[choice ?? 'sell']} A worm sometimes gets lucky. Check Tasks for crew goals, and Boat to invite friends.`
      : TEXT[step][1]);

  function cast() {
    step = 'waiting';
    Sfx.cast();
    timer = setTimeout(() => {
      step = 'biting';
      bittenAt = performance.now();
      Sfx.ding();
      requestAnimationFrame(() => input?.focus());
    }, 4000);
  }

  function type(e: Event) {
    if ((e as InputEvent).inputType?.startsWith('delete')) return;
    if (right < value.length) Sfx.oops(); else Sfx.tick();
    if (value === WORDS) step = 'caught';
  }

  function finish() {
    markTutorialSeen();
    game.screen = game.player?.name ? 'playing' : 'character';
  }

  // the boat, you and your line
  onMount(() => {
    let frame = 0;
    const draw = (now: number) => {
      const scene = canvas.getContext('2d')!, time = now / 1000;
      const rect = (c: string, x: number, y: number, w: number, h: number) => { scene.fillStyle = c; scene.fillRect(x, y, w, h); };
      rect('#fff', 0, 0, 150, 66);
      const bob = Math.round(Math.sin(time * 1.5)), deck = 40 + bob;
      const tip = Art.fisher(scene, 62, deck - 30, time, game.player?.wearing, game.player?.color ?? '#42ecf8');
      for (let row = 0; row < 16; row++) {
        const inset = Math.floor(row * row / 9);
        rect('#02183a', 20 + inset, deck + row, 90 - inset * 2, 1);
        if (row > 0 && row < 15) rect(row < 3 ? '#e0a860' : row % 4 ? '#b07034' : '#6e3f22', 21 + inset, deck + row, 88 - inset * 2, 1);
      }
      for (let x = 8; x < 144; x++) {
        const y = 52 + Math.round(Math.sin(x / 7 + time * 2) * 1.2);
        rect('#2f8fd0', x, y, 1, 1);
        rect('#9fe4f5', x, y + 1, 1, x < 12 || x > 139 ? 2 : 7);
      }
      const out = step === 'waiting' || step === 'biting';
      const tx = tip.x + 1, ty = tip.y + 1;
      const x = out ? 132 : tx, y = out ? 51 + (step === 'biting' ? (Math.floor(time * 10) % 2) * 3 : bob) : ty + 12;
      for (let i = 0; i <= 50; i++) {
        const t = i / 50;
        rect('#7886a0', Math.round(tx + (x - tx) * t), Math.round(ty + (y - ty) * t * t), 1, 1);
      }
      rect('#02183a', x - 2, y - 1, 5, 5); rect('#e23b3b', x - 1, y, 3, 2); rect('#f5faff', x - 1, y + 2, 3, 1);
      // the patience bar drains but stops short of empty: practice fish never leave
      if (step === 'biting') bar = Math.max(25, 100 - (now - bittenAt) / 200);
      frame = requestAnimationFrame(draw);
    };
    Art.ready.then(() => { frame = requestAnimationFrame(draw); });
    return () => { cancelAnimationFrame(frame); clearTimeout(timer); };
  });
</script>

<section id="tutorial" class="screen">
  <h2 id="tut-title">{TEXT[step][0]}</h2>
  <p id="tut-text" aria-live="polite">{text}</p>
  {#if step === 'caught'}<FishArt id="tut-fish" species={fish} />{/if}
  <canvas bind:this={canvas} id="tut-scene" width="150" height="66" aria-label="Practice boat"></canvas>
  {#if step === 'start'}<button id="tut-cast" onclick={cast}>Cast</button>{/if}
  {#if step === 'biting'}
    <div id="tut-typing">
      <p class="words"><b>{WORDS.slice(0, right)}</b><span>{WORDS.slice(right)}</span></p>
      <input class={["reel", { wrong: right < value.length }]} bind:this={input} bind:value oninput={type}
        aria-label="Type the words above" autocomplete="off" autocorrect="off" autocapitalize="off" spellcheck="false">
      <div class="bar"><i style:width="{bar}%"></i></div>
    </div>
  {/if}
  {#if step === 'caught'}
    <div id="tut-choice">
      <button onclick={() => { choice = 'sell'; step = 'done'; }}>Sell it</button>
      <button onclick={() => { choice = 'bait'; step = 'done'; }}>Save as bait</button>
      <button onclick={() => { choice = 'keep'; step = 'done'; }}>Put in aquarium</button>
    </div>
  {/if}
  {#if step === 'done'}<button id="tut-done" onclick={finish}>Start playing</button>{/if}
  <button id="tut-skip" onclick={finish}>Skip tutorial</button>
</section>
