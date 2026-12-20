<!-- Reel Chill. Connects to the game server and shows one screen at a time. -->
<script lang="ts">
  import { onMount } from 'svelte';
  import Tutorial from './components/Tutorial.svelte';
  import Character from './components/Character.svelte';
  import Game from './components/Game.svelte';
  import { Art } from './lib/art/art.js';
  import { Sfx } from './lib/art/sfx.js';
  import { game, prefs, savePrefs, connect } from './lib/net.svelte';
  import { syncMusic } from './lib/music';

  let logo: HTMLCanvasElement;
  let ready = $state(false);

  onMount(() => {
    Art.ready.then(() => { Art.logo(logo.getContext('2d')); ready = true; });
    // A shared link (?boat=CODE) takes you to that boat; otherwise you go to your own.
    connect({ boat: new URLSearchParams(location.search).get('boat') });
  });

  $effect(() => Sfx.setMuted(prefs.effectsMuted));

  function retry() {
    game.screen = 'connecting';
    connect({ boat: game.boat.code || new URLSearchParams(location.search).get('boat') });
  }
</script>

<main>
  <header>
    <h1><canvas bind:this={logo} id="logo" width="70" height="13" aria-hidden="true"></canvas><span class="sr-only">Reel Chill</span></h1>
    <span>
      <button onclick={() => { prefs.effectsMuted = !prefs.effectsMuted; savePrefs(); }}>Sounds: {prefs.effectsMuted ? 'off' : 'on'}</button>
      <button onclick={() => { prefs.muted = !prefs.muted; savePrefs(); syncMusic(); }}>Music: {prefs.muted ? 'off' : 'on'}</button>
    </span>
  </header>

  {#if game.reconnecting && game.screen === 'playing'}
    <p class="banner" role="alert">Lost the server. Reconnecting…</p>
  {/if}

  {#if game.screen === 'problem'}
    <section class="screen">
      <p>{game.problem}</p>
      <button onclick={retry}>{game.kicked ? 'Play in this tab instead' : 'Try again'}</button>
    </section>
  {:else if !ready || game.screen === 'connecting'}
    <section class="screen"><p>Rowing out to your boat…</p></section>
  {:else if game.screen === 'tutorial'}
    <Tutorial />
  {:else if game.screen === 'character'}
    <Character />
  {:else}
    <Game />
  {/if}
</main>
