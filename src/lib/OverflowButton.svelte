<script module lang="ts">
  export const previewLimit = 2;
</script>

<script lang="ts">
  let { total, label, expanded = false, disabled = false, onshow }: {
    total: number;
    label: string;
    expanded?: boolean;
    disabled?: boolean;
    onshow: (anchor: HTMLButtonElement) => void;
  } = $props();
  const remaining = $derived(total - previewLimit);
</script>

{#if remaining > 0}
  <button type="button" class="relation-more" aria-label={`Show all ${label} (${remaining} more)`}
    aria-haspopup="dialog" aria-expanded={expanded} {disabled} onclick={event => onshow(event.currentTarget)}>+{remaining}</button>
{/if}
