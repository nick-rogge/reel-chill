<!-- Who caught what on this boat. -->
<script lang="ts">
  import { game, speciesOf, weight } from '../../lib/net.svelte';

  const SHORT = 10;
  let full = $state(false);
  const time = (at: number) => new Date(at).toLocaleTimeString([], { hour: 'numeric', minute: '2-digit' });
</script>

<section id="log" class="tab">
  <ul id="loglist">
    {#each game.log.slice(0, full ? game.log.length : SHORT) as entry (entry.at + entry.name + entry.fish)}
      <li>
        {#if entry.player === game.you}<mark>{entry.name}</mark>{:else}<b>{entry.name}</b>{/if}
        caught <span class={speciesOf(entry.fish).rarity}>{entry.shiny ? 'Shiny ' : ''}{speciesOf(entry.fish).name}</span>
        <em>{entry.value} coins</em>
        <small>{weight(entry.size)} · {time(entry.at)}</small>
      </li>
    {/each}
  </ul>
  {#if game.log.length > SHORT}
    <button id="log-more" aria-expanded={full} onclick={() => (full = !full)}>{full ? '▲ Show less' : `▼ Show all ${game.log.length}`}</button>
  {/if}
</section>
