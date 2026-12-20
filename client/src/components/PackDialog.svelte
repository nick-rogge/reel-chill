<!-- The hat pack: tear it open, spin past a row of hats, stop on yours.
     The server already picked your hat; this just reveals it. -->
<script lang="ts">
  import { onMount } from 'svelte';
  import HatCard from './HatCard.svelte';
  import { Art } from '../lib/art/art.js';
  import { Sfx } from '../lib/art/sfx.js';
  import { game } from '../lib/net.svelte';

  let { hat }: { hat: string } = $props();
  let dialog: HTMLDialogElement, top: HTMLCanvasElement, body: HTMLCanvasElement, spinBox: HTMLDivElement, strip: HTMLDivElement;
  let stage = $state<'sealed' | 'torn' | 'spinning' | 'done'>('sealed');
  let offsetX = $state(0);
  let timer = 0, frame = 0;

  const REEL = { cards: 46, winner: 40, step: 104, seconds: 5.5 };
  const hats: { id: string; rarity: string }[] = Art.hatList;
  // How often each rarity flies PAST. Flashier than the real odds, which are
  // still what decided your hat (on the server).
  const SHOWN: [string, number][] = [['common', 45], ['rare', 30], ['special', 15], ['legendary', 10]];
  const won = $derived(hats.find(h => h.id === hat)!);
  function flashy() {
    let roll = Math.random() * 100;
    const rarity = (SHOWN.find(([, w]) => (roll -= w) < 0) ?? SHOWN[0])[0];
    const pool = hats.filter(h => h.rarity === rarity);
    return pool[Math.floor(Math.random() * pool.length)];
  }
  // svelte-ignore state_referenced_locally
  const cards = Array.from({ length: REEL.cards }, (_, i) => (i === REEL.winner ? hats.find(h => h.id === hat)! : flashy()));

  onMount(() => {
    Art.ready.then(() => Art.pack(top.getContext('2d'), body.getContext('2d')));
    dialog.showModal();
    return () => { clearTimeout(timer); cancelAnimationFrame(frame); };
  });

  function rip() {
    if (stage !== 'sealed') return;
    stage = 'torn';
    Sfx.rip();
    timer = setTimeout(spin, 600);
  }

  function spin() {
    stage = 'spinning';
    requestAnimationFrame(() => {
      const offset = Math.random() * 70 - 35; // don't always stop dead center
      const end = REEL.winner * REEL.step + 48 + offset - spinBox.clientWidth / 2;
      let start: number | null = null, passed = 0;
      const move = (now: number) => {
        start ??= now;
        const k = Math.min(1, (now - start) / (REEL.seconds * 1000));
        offsetX = end * (1 - (1 - k) ** 4); // fast, then agonisingly slow
        const under = Math.floor((offsetX + spinBox.clientWidth / 2) / REEL.step);
        if (under !== passed) { passed = under; Sfx.tick(); }
        if (k < 1) { frame = requestAnimationFrame(move); return; }
        stage = 'done';
        Sfx.ding();
      };
      frame = requestAnimationFrame(move);
    });
  }
</script>

<dialog id="rip" class={stage} aria-label="Hat pack" bind:this={dialog} onclose={() => (game.packHat = null)}>
  <button id="packet" aria-label="Rip open the pack" onclick={rip}>
    <canvas bind:this={top} id="pack-top" width="40" height="10"></canvas>
    <canvas bind:this={body} id="pack-body" width="40" height="46"></canvas>
    <small>click to rip</small>
  </button>
  <div id="spin" bind:this={spinBox}>
    <div id="strip" bind:this={strip} style:transform="translateX({-offsetX}px)">
      {#each cards as card, i}
        <div class={["slot", card.rarity, { won: stage === 'done' && i === REEL.winner }]} title={card.rarity}><HatCard hat={card.id} /></div>
      {/each}
    </div>
  </div>
  <div id="prize" aria-live="polite" class={stage === 'done' ? won.rarity : ''}>{stage === 'done' ? `You got a ${won.rarity} hat!` : ''}</div>
  <button id="collect" onclick={() => dialog.close()}>Keep it</button>
</dialog>
