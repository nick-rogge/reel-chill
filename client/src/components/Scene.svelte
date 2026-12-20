<!-- The boat with the whole crew on it. Hover a character for their name; click for their profile. -->
<script lang="ts">
  import { onMount } from 'svelte';
  import { Art } from '../lib/art/art.js';
  import { game, lines, levelOf, nameOf } from '../lib/net.svelte';
  import { drawScene, displaySeat, seatX, W, H } from '../lib/scene';

  let { onpress, onprofile }: { onpress: () => void; onprofile: (id: number) => void } = $props();
  let canvas: HTMLCanvasElement;

  const me = $derived(game.crew.find(m => m.id === game.you));
  const seated = $derived(game.crew.map(m => ({ ...m, shown: displaySeat(m.seat, me?.seat ?? 9, m.id === game.you) })));

  onMount(() => {
    const ctx = canvas.getContext('2d')!;
    let frame = 0;
    const draw = (now: number) => {
      const anglers = seated.map(m => ({
        seat: m.shown, yours: m.id === game.you, color: m.color, hat: m.hat, anim: lines.get(m.id),
      }));
      drawScene(ctx, now / 1000, anglers, game.weather.raining || game.weather.testRain);
      frame = requestAnimationFrame(draw);
    };
    Art.ready.then(() => { frame = requestAnimationFrame(draw); });
    return () => cancelAnimationFrame(frame);
  });
</script>

<div id="scene-wrap">
  <canvas bind:this={canvas} id="scene" width={W} height={H} aria-label="Your crew fishing from a ten-seat boat" onclick={onpress}></canvas>
  <div id="plates">
    {#each seated as m (m.id)}
      <button class="plate" style:left="{(seatX(m.shown) - 1) / W * 100}%" aria-label={nameOf(m)} onclick={() => onprofile(m.id)}>
        <b>{nameOf(m)} · Lv {levelOf(m.xp)}</b>
      </button>
    {/each}
  </div>
</div>
