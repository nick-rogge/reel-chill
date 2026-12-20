<!-- Every fish in the game: the ones you've caught, and silhouettes of the rest. -->
<script lang="ts">
  import FishArt from '../FishArt.svelte';
  import { game, weight, known } from '../../lib/net.svelte';

  const dex = (id: string) => game.player?.dex[id];
  const howToCatch = (id: string) => Object.keys(game.config!.chain).filter(bait => game.config!.chain[bait].includes(id));
</script>

<section id="catches" class="tab grid">
  {#each game.config?.fish ?? [] as f (f.id)}
    <div class="card">
      <FishArt species={f} shiny={!!dex(f.id)?.shiny} hidden={!dex(f.id)} offset />
      <div class={f.rarity}>{dex(f.id) ? f.name + (dex(f.id)!.shiny ? ' ✨' : '') : '???'}</div>
      <div>{dex(f.id) ? `x${dex(f.id)!.count} · best ${weight(dex(f.id)!.best)}` : f.rarity}</div>
      <small>{f.boss ? 'Only in the rain, with a crew'
        : `Bait: ${howToCatch(f.id).map(b => (b === 'worm' ? 'Worm' : known(b))).join(' or ')}${dex(f.id) && game.config!.perks[f.id] ? `. Perk: ${game.config!.perks[f.id]}` : ''}`}</small>
    </div>
  {/each}
</section>
