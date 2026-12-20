<!-- Crew tasks: everyone's catches count, and everyone aboard is paid when one is done. -->
<script lang="ts">
  import TaskRow from './TaskRow.svelte';
  import { game } from '../../lib/net.svelte';
</script>

<section id="tasks" class="tab">
  {#if game.tasks}
    <h2>This week</h2>
    <ul id="weeklist" class="tasklist"><TaskRow task={game.tasks.weekly} /></ul>
    <h2>Today</h2>
    <ul id="tasklist" class="tasklist">
      {#each game.tasks.daily as task}<TaskRow {task} />{/each}
    </ul>
  {/if}
</section>
