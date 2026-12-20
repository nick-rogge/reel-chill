<!-- What goes on the hook: a worm, a saved fish, or a golden lure. -->
<script lang="ts">
  import FishArt from './FishArt.svelte';
  import { game, speciesOf, known, boxSize } from '../lib/net.svelte';

  let { fishing }: { fishing: boolean } = $props();

  const counts = $derived.by(() => {
    const c: Record<string, number> = {};
    for (const id of game.player?.box ?? []) c[id] = (c[id] || 0) + 1;
    return c;
  });
  const hooks = $derived(['worm', ...Object.keys(counts), ...(game.player?.golden ? ['golden'] : [])]);
  $effect(() => { if (!hooks.includes(game.hook)) game.hook = 'worm'; });

  const catches = $derived(
    game.hook === 'worm' ? 'a common fish, and sometimes something much bigger'
      : game.hook === 'golden' ? 'rare or better'
      : (game.config?.chain[game.hook] ?? []).map(known).join(' or '));
</script>

<div id="baits" role="group" aria-label="What goes on the hook">
  {#each hooks as id (id)}
    <button class={{ on: id === game.hook }} aria-pressed={id === game.hook} disabled={fishing} onclick={() => (game.hook = id)}>
      {#if id === 'worm'}Worm
      {:else if id === 'golden'}Golden lure x{game.player?.golden}
      {:else}<FishArt species={speciesOf(id)} /> {speciesOf(id).name} x{counts[id]}{/if}
    </button>
  {/each}
</div>
<p id="bait-fish">Can catch: {catches} · bait box {game.player?.box.length ?? 0}/{boxSize()}</p>
