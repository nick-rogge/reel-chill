<!--
  Typing to reel a fish in. The clock starts the moment the fish bites: type at a
  comfortable pace and it's yours. This only shows how you're doing; the server
  times the catch itself and decides whether the fish stayed on.
-->
<script lang="ts">
  import { onMount } from 'svelte';
  import { Sfx } from '../lib/art/sfx.js';
  import { game, send } from '../lib/net.svelte';
  import type { Bite } from '../lib/types';

  let { bite }: { bite: Bite } = $props();
  let input: HTMLInputElement;
  let value = $state('');
  let furthest = 0, length = 0, mistakes = 0, forgiven = 0, sent = false;
  let startedAt = 0; // pushed earlier by each mistake, like the server does
  let patience = $state(1); // 1 = full bar
  let late = $state(false);
  let hit = $state(false);

  onMount(() => {
    // svelte-ignore state_referenced_locally
    startedAt = bite.at;
    // svelte-ignore state_referenced_locally
    forgiven = bite.forgive;
    input.focus();
    const timer = setInterval(() => {
      const behind = (Date.now() - startedAt) / 1000 / bite.par - 1; // 0 at par, 1 at twice par
      patience = Math.max(0, Math.min(1, (1 - behind) / 2));
      late = behind > 0;
      if (behind >= 1 && !sent) { sent = true; send({ type: 'give_up' }); }
    }, 100);
    return () => clearInterval(timer);
  });

  const right = $derived.by(() => {
    let n = 0;
    while (n < value.length && value[n] === bite.text[n]) n++;
    return n;
  });

  function check() {
    if (right > furthest) { furthest = right; Sfx.tick(); } // a click for each new letter
    // every wrong key costs time: check the character that was just typed
    const at = (input.selectionStart ?? value.length) - 1;
    const slipped = value.length > length && value[at] !== bite.text[at];
    length = value.length;
    if (slipped) {
      Sfx.oops();
      mistakes++;
      if (forgiven > 0) forgiven--; else startedAt -= bite.penalty * 1000;
      hit = false;
      requestAnimationFrame(() => { hit = true; }); // restarts the flash
    }
    if (value === bite.text && !sent) {
      sent = true;
      game.status = 'Reeling it in...';
      send({ type: 'reel', typed: value, mistakes });
    }
  }
</script>

<p class="words"><b>{bite.text.slice(0, right)}</b><span>{bite.text.slice(right)}</span></p>
<input class={["reel", { wrong: right < value.length }]} bind:this={input} bind:value oninput={check}
  onpaste={e => e.preventDefault()} ondrop={e => e.preventDefault()}
  aria-label="Type the words above" autocomplete="off" autocorrect="off" autocapitalize="off" spellcheck="false">
<div class={["bar", { hit }]} onanimationend={() => (hit = false)}><i class={{ low: late }} style:width="{patience * 100}%"></i></div>
