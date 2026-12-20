<!-- Your boat: invite friends, hop to another boat, home port, and the crew's biggest catches. -->
<script lang="ts">
  import { game, send, connect, nameOf, speciesOf, weight } from '../../lib/net.svelte';

  let code = $state('');
  let city = $state('');
  let copied = $state(false);

  const owner = $derived(game.boat.owner === game.you);
  const link = $derived(`${location.origin}/?boat=${game.boat.code}`);
  const leaders = $derived(game.crew.filter(m => m.biggest).sort((a, b) => b.biggest!.size - a.biggest!.size));
  const weather = $derived(game.weatherNote
    || (game.weather.port ? `${game.weather.port}: ${game.weather.raining ? 'raining 🌧' : 'dry'}` : 'No home port set.'));

  async function copy() {
    try { await navigator.clipboard.writeText(link); copied = true; setTimeout(() => (copied = false), 2000); }
    catch { prompt('Copy this link:', link); }
  }

  function join(e: SubmitEvent) {
    e.preventDefault();
    game.joinError = '';
    const wanted = code.trim().toUpperCase();
    if (!/^[ABCDEFGHJKLMNPQRSTUVWXYZ23456789]{6}$/.test(wanted)) { game.joinError = 'Boat codes are 6 letters and numbers.'; return; }
    code = '';
    connect({ boat: wanted });
  }

  function setPort(e: SubmitEvent) {
    e.preventDefault();
    game.weatherNote = 'Looking...';
    send({ type: 'port', city });
  }
</script>

<section id="more" class="tab">
  <p id="who">{nameOf(game.player!)} · Boat <b>{game.boat.code}</b> · {game.crew.length} aboard</p>

  <h2>Invite friends</h2>
  <p>Share the code <b>{game.boat.code}</b>, or send this link:</p>
  <button onclick={copy}>{copied ? 'Copied!' : 'Copy invite link'}</button>

  <h2>Go to another boat</h2>
  <form id="join" onsubmit={join}>
    <input id="code" bind:value={code} maxlength="6" placeholder="BOAT CODE" autocomplete="off" aria-label="Boat code" required>
    <button>Join</button>
  </form>
  <div id="join-error" role="alert">{game.joinError}</div>
  <button onclick={() => connect({ create: true })}>Make a new boat</button>

  {#if owner}
    <form id="port" onsubmit={setPort}>
      <label for="city">Home port (for real rain)</label>
      <input id="city" bind:value={city} maxlength="40" placeholder="City" autocomplete="off" required>
      <button>Set</button>
    </form>
  {/if}
  <p id="weather">{weather}</p>

  <h2>Biggest catches</h2>
  {#if leaders.length}
    <ol id="leaders">
      {#each leaders as m (m.id)}
        <li>
          {#if m.id === game.you}<mark>{nameOf(m)}</mark>{:else}<b>{nameOf(m)}</b>{/if}
          <small>{m.biggest!.shiny ? 'Shiny ' : ''}{speciesOf(m.biggest!.id).name}, {weight(m.biggest!.size)}</small>
        </li>
      {/each}
    </ol>
  {:else}
    <p>No catches yet.</p>
  {/if}

  <button onclick={() => (game.screen = 'character')}>Edit character</button>
  <button onclick={() => (game.screen = 'tutorial')}>How to play</button>
</section>
