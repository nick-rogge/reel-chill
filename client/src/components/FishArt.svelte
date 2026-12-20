<!-- A fish drawn into a small canvas. Shiny ones keep shimmering. -->
<script lang="ts">
  import { Art } from '../lib/art/art.js';
  import type { Species } from '../lib/types';

  let { species, shiny = false, hidden = false, id = undefined, offset = false }:
    { species: Species | null | undefined; shiny?: boolean; hidden?: boolean; id?: string; offset?: boolean } = $props();
  let canvas: HTMLCanvasElement;

  function paint() {
    if (!canvas) return;
    const ctx = canvas.getContext('2d')!;
    if (!species) { ctx.clearRect(0, 0, canvas.width, canvas.height); return; }
    if (offset && !species.boss) {
      // dex cards: a 32x32 tile with the fish nudged into the middle
      canvas.width = canvas.height = 32;
      Art.fish(ctx, 2, 7, species, shiny);
    } else {
      [canvas.width, canvas.height] = Art.box(species);
      Art.fish(ctx, 0, 0, species, shiny);
    }
    if (hidden) { // not caught yet: a silhouette
      ctx.globalCompositeOperation = 'source-in';
      ctx.fillStyle = '#02183a';
      ctx.fillRect(0, 0, canvas.width, canvas.height);
      ctx.globalCompositeOperation = 'source-over';
    }
  }

  $effect(() => {
    void species; void shiny; void hidden;
    Art.ready.then(paint);
    if (!shiny || hidden) return;
    const timer = setInterval(() => { if (canvas?.offsetParent) paint(); }, 80);
    return () => clearInterval(timer);
  });
</script>

<canvas bind:this={canvas} {id} width="28" height="19" aria-hidden="true"></canvas>
