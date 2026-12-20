<!-- The boss fight. The whole crew types at once; the server adds it all up. -->
<script lang="ts">
  import { onMount } from 'svelte';
  import { Art } from '../lib/art/art.js';
  import { Sfx } from '../lib/art/sfx.js';
  import { game, send } from '../lib/net.svelte';

  let dialog: HTMLDialogElement, input: HTMLInputElement, art: HTMLCanvasElement;
  let value = $state('');
  let typed = 0, typos = 0;
  const word = $derived(game.bossWord ?? '');
  const fight = $derived(game.boss?.phase === 'fighting' ? game.boss : null);
  const right = $derived.by(() => { let n = 0; while (n < value.length && value[n] === word[n]) n++; return n; });

  $effect(() => { void word; value = ''; typed = 0; typos = 0; input?.focus(); });

  function oninput() {
    const at = (input.selectionStart ?? value.length) - 1;
    if (value.length > typed && value[at] !== word[at]) { typos++; Sfx.oops(); }
    typed = value.length;
    if (value === word) { Sfx.tick(); send({ type: 'boss_word', word, typos }); }
  }

  onMount(() => {
    dialog.showModal();
    input.focus();
    // It thrashes about in a storm.
    const ctx = art.getContext('2d')!, species = game.config!.fish.find(f => f.boss);
    let frame = 0;
    const draw = () => {
      const t = performance.now() / 1000;
      ctx.fillStyle = '#35506e';
      ctx.fillRect(0, 0, 96, 60);
      if (Math.sin(t * 2.3) > 0.985) { ctx.fillStyle = '#cdfdff'; ctx.fillRect(0, 0, 96, 60); }
      Art.fish(ctx, 16 + Math.round(Math.sin(t * 3) * 6), 16 + Math.round(Math.sin(t * 5) * 3), species, false, Math.round(Math.sin(t * 8)));
      for (let x = 0; x < 96; x++) {
        const y = 40 + Math.round(Math.sin(x / 5 + t * 6) * 2);
        ctx.fillStyle = '#9fe4f5'; ctx.fillRect(x, y, 1, 1);
        ctx.fillStyle = 'rgba(47, 143, 208, .75)'; ctx.fillRect(x, y + 1, 1, 60 - y);
      }
      ctx.fillStyle = '#cdfdff';
      for (let i = 0; i < 30; i++) ctx.fillRect(Math.floor((i * 37 + t * 20) % 96), Math.floor((i * 23 + t * 90) % 60), 1, 3);
      frame = requestAnimationFrame(draw);
    };
    frame = requestAnimationFrame(draw);
    return () => cancelAnimationFrame(frame);
  });
</script>

<!-- Escape closes the dialog, which means letting go -->
<dialog id="boss" aria-label="Boss fight" bind:this={dialog} onclose={() => { if (game.bossWord) send({ type: 'boss_quit' }); }}>
  <h2>The Storm Leviathan</h2>
  <canvas bind:this={art} id="boss-art" width="96" height="60" aria-hidden="true"></canvas>
  <label for="boss-stamina">Its strength</label>
  <div class="bar"><i id="boss-stamina" class="low" style:width="{Math.max(0, fight?.stamina ?? 100)}%"></i></div>
  <label for="boss-time">Time left</label>
  <div class="bar"><i id="boss-time" style:width="{Math.max(0, (fight?.left ?? 0) / game.config!.boss.fightSeconds * 100)}%"></i></div>
  <p id="boss-crew">{fight?.fighters ?? 1} of you are pulling · {game.crew.length} aboard</p>
  <p class="words"><b>{word.slice(0, right)}</b><span>{word.slice(right)}</span></p>
  <input class={["reel", { wrong: right < value.length }]} bind:this={input} bind:value {oninput}
    onpaste={e => e.preventDefault()} ondrop={e => e.preventDefault()}
    aria-label="Type the word above" autocomplete="off" autocorrect="off" autocapitalize="off" spellcheck="false">
  <button onclick={() => dialog.close()}>Let go</button>
</dialog>
