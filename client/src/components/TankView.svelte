<!-- The aquarium below deck. Everyone aboard keeps their tank fish here. -->
<script lang="ts">
  import { onMount } from 'svelte';
  import FishArt from './FishArt.svelte';
  import { Art } from '../lib/art/art.js';
  import { Aquarium } from '../lib/art/aquarium.js';
  import { game, send, speciesOf, weight, nameOf } from '../lib/net.svelte';

  let canvas: HTMLCanvasElement, labels: HTMLDivElement;
  let sure = $state<string | null>(null); // selling asks twice, a named fish is hard to lose

  const mine = $derived(game.player?.tank ?? []);
  const fishing = $derived(game.crew.find(m => m.id === game.you)?.state !== 'idle');
  const swimming = $derived(game.crew.flatMap(m =>
    (m.id === game.you ? mine : m.tank).map(f => ({ ...f, by: f.by || nameOf(m), mine: m.id === game.you, species: speciesOf(f.id) }))));

  onMount(() => {
    const ctx = canvas.getContext('2d')!;
    let frame = 0;
    const draw = (now: number) => {
      Aquarium.draw(ctx, labels, swimming, now / 1000);
      frame = requestAnimationFrame(draw);
    };
    Art.ready.then(() => { frame = requestAnimationFrame(draw); });
    return () => cancelAnimationFrame(frame);
  });

  function perkNote(i: number) {
    const f = mine[i], perk = game.config!.perks[f.id];
    if (!perk) return '';
    const copy = mine.findIndex(o => o.id === f.id) !== i;
    return copy ? ' · no extra perk, you already have one' : ` · perk: ${perk}`;
  }

  // Names save when you leave the box or press Enter.
  function rename(key: string, name: string) { send({ type: 'tank_name', key, name }); }
</script>

<div id="tank-view">
  <div id="tank-wrap">
    <canvas bind:this={canvas} id="tank" width="304" height="172" aria-label="The aquarium below deck"></canvas>
    <div id="tank-labels" bind:this={labels}></div>
  </div>
  <p id="tank-count">Your spots: {mine.length} of {game.config?.tankSlots} used{mine.length ? '' : '. Catch something and choose "Put in aquarium".'}</p>
  <ul id="tank-list">
    {#each mine as f, i (f.key)}
      <li>
        <FishArt species={speciesOf(f.id)} shiny={f.shiny} />
        <div>
          <input maxlength="16" placeholder="Name your fish" value={f.name} aria-label="Name your {speciesOf(f.id).name}"
            onchange={e => rename(f.key, e.currentTarget.value)}
            onkeydown={e => { if (e.key === 'Enter') e.currentTarget.blur(); }}>
          <small>{f.shiny ? 'Shiny ' : ''}{speciesOf(f.id).name}, {weight(f.size)} · caught by {f.by}{perkNote(i)}</small>
        </div>
        <button disabled={fishing} onblur={() => (sure = null)}
          onclick={() => { if (sure !== f.key) { sure = f.key; return; } send({ type: 'tank_sell', key: f.key }); sure = null; }}>
          {sure === f.key ? 'Sure?' : `Sell ${f.value}`}
        </button>
      </li>
    {/each}
  </ul>
</div>
