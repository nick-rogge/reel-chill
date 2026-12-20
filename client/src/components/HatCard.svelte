<!-- A hat card, or the back of one you haven't found yet. Special and legendary cards sparkle. -->
<script lang="ts">
  import { Art } from '../lib/art/art.js';

  let { hat = null, back = null, cls = 'hatcard' }: { hat?: string | null; back?: string | null; cls?: string } = $props();
  let canvas: HTMLCanvasElement;

  $effect(() => {
    const ctx = canvas.getContext('2d')!;
    const h = hat, b = back;
    Art.ready.then(() => { if (h) Art.card(ctx, h); else if (b) Art.cardBack(ctx, b); });
    if (!h || !/^(special|legendary)/.test(h)) return;
    const timer = setInterval(() => Art.card(ctx, h, performance.now() / 1000), 100);
    return () => clearInterval(timer);
  });
</script>

<canvas bind:this={canvas} class={cls} width="32" height="44"></canvas>
