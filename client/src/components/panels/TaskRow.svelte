<script lang="ts">
  import type { TaskRow } from '../../lib/types';
  let { task }: { task: TaskRow } = $props();
</script>

<li class={{ done: task.done }}>
  <b>{task.title}</b>
  <em>{task.done ? '✓ Done' : task.reward}</em>
  <div class="xp"><i style:width="{task.count / task.target * 100}%"></i></div>
  <small>{task.count} of {task.target}{task.note ? ` · ${task.note}` : ''}</small>
</li>
