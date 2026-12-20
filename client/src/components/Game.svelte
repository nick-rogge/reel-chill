<!-- The game screen: side menu, the boat (or aquarium), and the open panel. -->
<script lang="ts">
  import Scene from './Scene.svelte';
  import CatchCard from './CatchCard.svelte';
  import Reel from './Reel.svelte';
  import Baits from './Baits.svelte';
  import TankView from './TankView.svelte';
  import BossDialog from './BossDialog.svelte';
  import PackDialog from './PackDialog.svelte';
  import Tasks from './panels/Tasks.svelte';
  import Dex from './panels/Dex.svelte';
  import Hats from './panels/Hats.svelte';
  import Log from './panels/Log.svelte';
  import Profile from './panels/Profile.svelte';
  import Boat from './panels/Boat.svelte';
  import { game, send } from '../lib/net.svelte';

  type Tab = 'tasks' | 'catches' | 'hats' | 'more' | 'log' | 'player';
  let tab = $state<Tab | null>(null);
  let viewing = $state(0); // whose profile is open

  const me = $derived(game.crew.find(m => m.id === game.you));
  const fishing = $derived(!!me && me.state !== 'idle');
  const action = $derived(fishing ? 'Fishing...' : game.player?.pending ? 'Sell or keep first' : 'Cast');
  const bossButton = $derived(
    game.boss?.phase === 'calling' ? '⚡ Something massive is circling! Join the fight'
      : game.boss?.phase === 'fighting' && !game.bossWord ? '⚡ The crew is fighting the Leviathan! Jump in' : null);

  function press() {
    if (game.view !== 'boat' || game.bossWord) return;
    if (fishing) { (document.querySelector('.reel') as HTMLInputElement | null)?.focus(); return; }
    if (game.player?.pending) { game.status = 'First sell your catch or put it in the aquarium.'; return; }
    send({ type: 'cast', hook: game.hook });
  }

  // Space casts, unless you're typing somewhere.
  function onkeydown(e: KeyboardEvent) {
    if (e.key === 'Escape' && tab === 'player') tab = null;
    if (e.code !== 'Space' || game.packHat || (e.target as Element).closest('button, select, input')) return;
    e.preventDefault();
    if (!e.repeat) press();
  }

  const open = (t: Tab) => (tab = tab === t ? null : t);
  const TABS: [Tab, string][] = [['tasks', 'Tasks'], ['catches', 'Fish'], ['hats', 'Hats'], ['more', 'Boat'], ['log', 'Log']];
</script>

<svelte:window {onkeydown} />

<section id="game">
  <nav>
    <strong id="coins">{game.player?.coins ?? 0} coins</strong>
    <button id="view-toggle" onclick={() => (game.view = game.view === 'tank' ? 'boat' : 'tank')}>
      {game.view === 'tank' ? '▲ Boat' : 'Aquarium'}
    </button>
    {#each TABS as [id, label]}
      <button class={{ on: tab === id }} onclick={() => open(id)}>{label}</button>
    {/each}
    {#if game.dev}
      <button class={{ on: game.weather.testRain }} aria-pressed={game.weather.testRain}
        onclick={() => send({ type: 'test_rain', on: !game.weather.testRain })}>Test: rain + boss</button>
    {/if}
  </nav>

  <div id="stage">
    {#if game.view === 'boat'}
      <div id="boat-view">
        {#if bossButton}<button id="boss-call" onclick={() => send({ type: 'boss_join' })}>{bossButton}</button>{/if}
        <CatchCard />
        <Scene onpress={press} onprofile={id => { viewing = id; tab = 'player'; }} />
        <div id="status" aria-live="polite">{game.status}</div>
        <div id="mechanic-ui">
          {#if game.bite}{#key game.bite.at}<Reel bite={game.bite} />{/key}{/if}
        </div>
        <button id="action" disabled={action !== 'Cast'} onclick={press}>{action}</button>
        <Baits {fishing} />
      </div>
    {:else}
      <TankView />
    {/if}
  </div>

  {#if tab}
    <aside id="panel">
      {#if tab === 'tasks'}<Tasks />
      {:else if tab === 'catches'}<Dex />
      {:else if tab === 'hats'}<Hats />
      {:else if tab === 'log'}<Log />
      {:else if tab === 'more'}<Boat />
      {:else if tab === 'player'}<Profile id={viewing} onclose={() => (tab = null)} />{/if}
    </aside>
  {/if}
</section>

{#if game.bossWord}<BossDialog />{/if}
{#if game.packHat}<PackDialog hat={game.packHat} />{/if}
