<!-- Hat packs and your hat collection. -->
<script lang="ts">
  import HatCard from '../HatCard.svelte';
  import { Art } from '../../lib/art/art.js';
  import { game, send } from '../../lib/net.svelte';

  const hats: { id: string; rarity: string }[] = Art.hatList;
  const p = $derived(game.player!);
  const price = $derived(game.config!.packPrice);
</script>

<section id="hats" class="tab">
  <button id="pack" disabled={p.coins < price || p.hats.length === hats.length} onclick={() => send({ type: 'pack' })}>
    Open a hat pack ({price} coins)
  </button>
  <div id="hatlist" class="grid">
    {#each hats as h (h.id)}
      {#if p.hats.includes(h.id)}
        <button class={['card', { on: p.wearing === h.id }]} onclick={() => send({ type: 'wear', hat: p.wearing === h.id ? null : h.id })}>
          <HatCard hat={h.id} />
          <div class={h.rarity}>{h.id.replace('_', ' #')}</div>
          <div>{p.wearing === h.id ? 'wearing' : 'wear'}</div>
        </button>
      {:else}
        <div class="card">
          <HatCard back={h.rarity} />
          <div class={h.rarity}>???</div>
          <div>{h.rarity}</div>
        </div>
      {/if}
    {/each}
  </div>
</section>
