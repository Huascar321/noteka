<script lang="ts">
  let { title, state, disabled = false, ontoggle }: {
    title: string;
    state?: string | null;
    disabled?: boolean;
    ontoggle: () => void | Promise<void>;
  } = $props();

  const done = $derived(state === 'done');
  const doing = $derived(state === 'doing');
</script>

<button type="button" class="task-status-toggle" role="checkbox" aria-checked={doing ? 'mixed' : done}
  aria-label={`${done ? 'Mark pending' : 'Mark complete'}: ${title}`}
  title={done ? 'Completed · mark pending' : doing ? 'Doing · mark complete' : 'Pending · mark complete'}
  {disabled} onclick={() => void ontoggle()}>
  <span class="task-status-mark" class:complete={done} class:doing aria-hidden="true">{done ? '✓' : ''}</span>
</button>
