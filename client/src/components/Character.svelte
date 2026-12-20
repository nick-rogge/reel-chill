<!-- Name and color. Your character is the same on every boat. -->
<script lang="ts">
  import { onMount } from 'svelte';
  import { Art } from '../lib/art/art.js';
  import { game, send } from '../lib/net.svelte';

  let name = $state(game.player?.name ?? '');
  let color = $state(game.player?.color ?? '#42ecf8');
  let canvas: HTMLCanvasElement;
  const first = !game.player?.name;

  onMount(() => {
    let time = 0;
    const timer = setInterval(() => {
      const ctx = canvas.getContext('2d')!;
      ctx.clearRect(0, 0, 32, 32);
      Art.fisher(ctx, 0, 0, time += 0.05, game.player?.wearing, color);
    }, 50);
    return () => clearInterval(timer);
  });

  function climbAboard(e: SubmitEvent) {
    e.preventDefault();
    if (!name.trim()) { name = ''; return; }
    send({ type: 'profile', name: name.trim(), color });
    game.screen = 'playing';
  }
</script>

<section id="character" class="screen">
  <canvas bind:this={canvas} id="preview" width="32" height="32" aria-label="Preview of your character"></canvas>
  <form id="creator" onsubmit={climbAboard}>
    <label>Name <input bind:value={name} maxlength="16" autocomplete="off" required></label>
    <label>Color <input bind:value={color} type="color"></label>
    <button>{first ? 'Climb aboard' : 'Save'}</button>
    {#if !first}<button type="button" onclick={() => (game.screen = 'playing')}>Back</button>{/if}
  </form>
</section>
