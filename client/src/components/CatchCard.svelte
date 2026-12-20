<!-- A fresh catch waits here until you sell it, save it as bait or keep it. -->
<script lang="ts">
  import FishArt from './FishArt.svelte';
  import { game, send, speciesOf, weight, known, boxSize } from '../lib/net.svelte';

  const p = $derived(game.player?.pending);
  const species = $derived(p ? speciesOf(p.id) : null);
  const prey = $derived(p ? game.config!.chain[p.id] : undefined);
  const boxFull = $derived((game.player?.box.length ?? 0) >= boxSize());
  const tankUsed = $derived(game.player?.tank.length ?? 0);
  const tankFull = $derived(tankUsed >= (game.config?.tankSlots ?? 2));

  function bait() {
    send({ type: 'bait' });
    game.hook = p!.id; // put it straight on the hook
  }
</script>

<div id="catch" aria-live="polite">
  {#if p && species}
    <FishArt id="catch-art" {species} shiny={p.shiny} />
    <strong id="catch-name" class={species.rarity}>{p.shiny ? 'Shiny ' : ''}{species.name}</strong>
    <span id="catch-weight">{weight(p.size)}{game.config!.perks[p.id] ? ` · tank perk: ${game.config!.perks[p.id]}` : ''}</span>
    <div id="catch-choice">
      <button onclick={() => send({ type: 'sell' })}>Sell for {p.value} coins</button>
      <button disabled={!prey || boxFull} onclick={bait}>
        {!prey ? 'Too big to use as bait' : boxFull ? 'Bait box is full' : `Save as bait for ${prey.map(known).join(' or ')}`}
      </button>
      <button disabled={tankFull} onclick={() => { send({ type: 'keep' }); game.view = 'tank'; }}>
        {tankFull ? `Your tank spots are full (${tankUsed}/${game.config!.tankSlots})` : 'Put in aquarium'}
      </button>
    </div>
  {/if}
</div>
