<!-- A crew member's profile: level, and their biggest catch. -->
<script lang="ts">
  import { onMount } from 'svelte';
  import FishArt from '../FishArt.svelte';
  import { Art } from '../../lib/art/art.js';
  import { game, levelOf, nameOf, speciesOf, weight } from '../../lib/net.svelte';

  let { id, onclose }: { id: number; onclose: () => void } = $props();
  let canvas: HTMLCanvasElement;

  const m = $derived(game.crew.find(c => c.id === id) ?? game.crew.find(c => c.id === game.you));
  const xpPer = $derived(game.config?.xpPerLevel ?? 25);
  const level = $derived(m ? levelOf(m.xp) : 1);
  const floor = $derived(xpPer * (level - 1) ** 2), next = $derived(xpPer * level ** 2);

  onMount(() => {
    const draw = () => { // the character on the open profile
      if (!m) return;
      const ctx = canvas.getContext('2d')!;
      ctx.clearRect(0, 0, 32, 32);
      Art.fisher(ctx, 0, 0, performance.now() / 1000, m.hat, m.color);
    };
    Art.ready.then(draw);
    const timer = setInterval(draw, 50);
    return () => clearInterval(timer);
  });
</script>

<section id="player" class="tab">
  <button id="player-close" aria-label="Close profile" onclick={onclose}>✕</button>
  <canvas bind:this={canvas} id="player-art" width="32" height="32" aria-hidden="true"></canvas>
  {#if m}
    <h2 id="player-name">{nameOf(m)}</h2>
    <p id="player-level">Level {level} · {m.xp - floor} / {next - floor} XP</p>
    <div class="xp"><i id="player-xp" style:width="{(m.xp - floor) / (next - floor) * 100}%"></i></div>
    <h3>Biggest catch</h3>
    <FishArt id="player-fish" species={m.biggest ? speciesOf(m.biggest.id) : null} shiny={m.biggest?.shiny} />
    <p id="player-catch">{m.biggest ? `${m.biggest.shiny ? 'Shiny ' : ''}${speciesOf(m.biggest.id).name}, ${weight(m.biggest.size)}` : 'Nothing caught yet.'}</p>
  {/if}
</section>
