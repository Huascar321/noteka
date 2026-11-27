<script lang="ts">
  import type { Snippet } from 'svelte';
  import AppIcon from './AppIcon.svelte';
  import type { EntityRef, HomeGroup } from './contracts.generated';
  import { visualIconName } from './visual-icon';

  let { group, project, label, onopen, children }: {
    group: HomeGroup;
    project?: EntityRef;
    label: string;
    onopen: (id: string) => Promise<void>;
    children: Snippet;
  } = $props();

  const id = $props.id();
  let expanded = $state(true);
  const title = $derived(label + (group.project_archived ? ' · archived' : ''));
  const toggleLabel = $derived(`${expanded ? 'Hide' : 'Show'} tasks in ${label}`);
</script>

{#snippet chevron()}
  <AppIcon name={expanded ? 'chevron-down' : 'chevron-right'} size={16} />
{/snippet}

{#snippet count()}
  <span class="task-group-count" title="Occurrences on this page">{group.entity_ids.length}</span>
{/snippet}

<div class="home-group task-group" data-group-key={group.key}>
  <div class="task-group-header">
    {#if group.project_id}
      <button type="button" class="task-group-toggle" aria-label={toggleLabel} aria-expanded={expanded} aria-controls={id} onclick={() => expanded = !expanded}>
        {@render chevron()}
      </button>
      <button type="button" class="task-group-project" aria-label={`Open ${title}`} {title} onclick={() => void onopen(group.project_id!)}>
        {#if project}<AppIcon name={visualIconName(project.icon, 'project')} color={project.icon_color ?? undefined} size={20} />{/if}
        <span class="task-group-title">{title}</span>
      </button>
      {@render count()}
    {:else}
      <button type="button" class="task-group-toggle task-group-toggle-label" aria-label={toggleLabel} aria-expanded={expanded} aria-controls={id} onclick={() => expanded = !expanded}>
        {@render chevron()}
        <span>{label}</span>
        {@render count()}
      </button>
    {/if}
  </div>
  <div {id} hidden={!expanded}>{@render children()}</div>
</div>
