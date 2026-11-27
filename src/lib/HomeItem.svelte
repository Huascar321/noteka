<script module lang="ts">
  const dateFormats = {
    long: new Intl.DateTimeFormat('en-US', { month: 'long', day: 'numeric', year: 'numeric', timeZone: 'UTC' }),
    short: new Intl.DateTimeFormat('en-US', { month: 'short', day: 'numeric', year: 'numeric', timeZone: 'UTC' }),
  };
</script>

<script lang="ts">
  import type { HomeItem } from './contracts.generated';
  import AppIcon from './AppIcon.svelte';
  import HighPriorityIcon from './HighPriorityIcon.svelte';
  import TaskCheckbox from './TaskCheckbox.svelte';
  import { visualIconName } from './visual-icon';
  import { noteTypeLabels as noteLabels } from './note-types';
  let { item, onopen, taskStyle = false, noteDateFormat, taskDetails, ontoggle, toggleDisabled = false, omitContextId }: {
    item: HomeItem; onopen: (id: string, hint?: Pick<HomeItem['entity'], 'kind' | 'title'>) => Promise<void>; taskStyle?: boolean; noteDateFormat?: Intl.DateTimeFormat;
    taskDetails?: 'dates' | 'no-due'; ontoggle?: (item: HomeItem) => Promise<void>; toggleDisabled?: boolean; omitContextId?: string;
  } = $props();
  const priorityDescription = $props.id();
  const noteStyle = $derived(!!noteDateFormat);
  let toggling = $state(false);
  const highPriority = $derived(!!taskDetails && item.metadata.priority === 'high');
  const stateLabel = $derived(item.metadata.state === 'doing' ? 'Doing' : taskDetails && item.metadata.state === 'todo' ? 'To Do' : item.metadata.state);
  const defaultTaskIcon = $derived(taskStyle && (!item.entity.icon || item.entity.icon === 'task'));
  async function toggle() {
    if (!ontoggle || toggling || toggleDisabled) return;
    toggling = true;
    try { await ontoggle(item); } finally { toggling = false; }
  }
  const contexts = $derived(noteStyle ? [...item.context].sort((a, b) => ({ tag: 0, project: 1, person: 2, note: 3, task: 4 })[a.kind] - ({ tag: 0, project: 1, person: 2, note: 3, task: 4 })[b.kind]) : item.context);
  const visibleContexts = $derived((noteStyle || omitContextId)
    ? contexts.filter(context => context.id !== omitContextId && (!noteStyle || context.kind !== 'person'))
    : contexts);
  const lastNote = $derived(item.summary?.kind === 'tag' ? item.summary.last_note : null);
  function fallbackIcon(entity: HomeItem['entity']) {
    const title = entity.title.trim().toLowerCase();
    if (title === 'home') return 'home';
    if (title === 'notes') return 'notebook';
    if (title === 'tasks') return 'task';
    if (title === 'projects') return 'project';
    return ({ task: 'task', note: 'file-text', project: 'project', tag: 'tag', person: 'person' })[entity.kind] as never;
  }
  const icon = $derived(visualIconName(item.entity.icon, fallbackIcon(item.entity)));
  const color = $derived(item.entity.icon_color ?? undefined);
  function dateLabel(value: string, month: 'long' | 'short' = 'long'): string {
    const date = new Date(`${value}T12:00:00Z`);
    return Number.isFinite(date.getTime()) ? dateFormats[month].format(date) : value;
  }
</script>

{#snippet labeledDate(label: string, timestamp: string, display: string, provenance?: string, taskColumn?: 'planned' | 'due')}
  <span class="task-row-date" class:task-row-planned={taskColumn === 'planned'} class:task-row-due={taskColumn === 'due'}><span>{label}</span> <time datetime={timestamp} title={provenance}>{display}</time></span>
{/snippet}

{#snippet noteDate(label: string, local: string, source?: string | null)}
  {@const timestamp = source ?? local}
  {@const date = new Date(timestamp)}
  {#if noteDateFormat && Number.isFinite(date.getTime())}
    {@render labeledDate(label, timestamp, noteDateFormat.format(date), `${source ? 'Imported source' : 'Local workspace'} · ${timestamp}`)}
  {:else}
    <span class="task-row-date"><span>{label}</span> <span aria-label="Date unavailable">—</span></span>
  {/if}
{/snippet}

{#snippet contextButtons()}
  {#each visibleContexts as context (context.id)}<button class="home-context task-project-reference" title={noteStyle ? context.title : undefined} onclick={() => void onopen(context.id)}><AppIcon name={visualIconName(context.icon, context.kind === 'project' ? 'project' : context.kind === 'person' ? 'person' : 'tag')} color={context.icon_color ?? undefined} size={19} /><span>{context.title}{context.archived_at ? " · archived" : ''}</span></button>{/each}
{/snippet}

<article class="home-item" class:home-task-row={taskStyle || noteStyle} class:home-note-row={noteStyle} data-entity-id={item.entity.id}>
  {#if taskStyle}
    <div class="home-task-main">
      <TaskCheckbox title={item.entity.title} state={item.metadata.state} disabled={toggling || toggleDisabled} ontoggle={toggle} />
      <button class="home-open" onclick={() => void onopen(item.entity.id, item.entity)} aria-label={`Open ${item.entity.title}`} aria-describedby={highPriority ? priorityDescription : undefined}>
        {#if !defaultTaskIcon}<span class="home-kind" aria-hidden="true"><AppIcon name={icon} color={color} size={16} /></span>{/if}
        <span class="home-item-title" title={item.entity.title}>{item.entity.title}</span>
        {#if highPriority}<HighPriorityIcon />{/if}
      </button>
      {#if highPriority}<span class="sr-only" id={priorityDescription}>High priority</span>{/if}
    </div>
  {:else}
    <button class="home-open" onclick={() => void onopen(item.entity.id, item.entity)} aria-label={`Open ${item.entity.title}`}>
      <span class="home-kind" aria-hidden="true"><AppIcon name={icon} color={color} size={16} /></span>
      <span class="home-item-title" title={item.entity.title}>{item.entity.title}</span>
    </button>
  {/if}
  <div class="home-item-meta" class:task-row-meta={!!taskDetails} class:task-row-no-due={taskDetails === 'no-due'} class:note-row-meta={noteStyle}>
    {#if taskDetails && visibleContexts.length}
      <div class="task-row-context">{@render contextButtons()}</div>
    {:else if noteStyle && visibleContexts.length}
      <div class="note-row-context">{@render contextButtons()}</div>
    {:else if taskStyle}
      {@render contextButtons()}
    {/if}
    {#if stateLabel && (!taskStyle || taskDetails || item.metadata.state === 'doing')}<span class="home-badge" class:task-row-status={!!taskDetails} class:done={item.metadata.state === 'done'} class:doing={item.metadata.state === 'doing'}>{stateLabel}</span>{/if}
    {#if item.metadata.classification}<span class="home-badge">{item.metadata.classification}</span>{/if}
    {#if taskDetails}
      <div class="task-row-dates" class:no-due={taskDetails === 'no-due'}>
        {#if item.metadata.planned_date}
          {@render labeledDate('Planned', item.metadata.planned_date, dateLabel(item.metadata.planned_date, 'short'), undefined, 'planned')}
        {/if}
        {#if taskDetails === 'dates' && item.metadata.due_date}
          {@render labeledDate('Due', item.metadata.due_date, dateLabel(item.metadata.due_date, 'short'), undefined, 'due')}
        {/if}
      </div>
    {:else if item.metadata.due_date}
      <time datetime={item.metadata.due_date}>{taskStyle ? dateLabel(item.metadata.due_date) : `Due ${item.metadata.due_date}`}</time>
    {/if}
    {#if noteStyle}
      {#if item.metadata.note_type}
        {@const noteType = noteLabels[item.metadata.note_type] ?? item.metadata.note_type}
        <span class="note-type" class:plan={item.metadata.note_type === 'plan'} title={noteType}>{noteType}</span>
      {/if}
      <div class="task-row-dates note-row-dates">
        {@render noteDate('Created', item.entity.created_at, item.metadata.source_created_at)}
        {@render noteDate('Modified', item.entity.updated_at, item.metadata.source_updated_at)}
      </div>
    {:else if item.entity.kind === 'note'}
      <span>{item.metadata.updated_days_ago == null ? "Age unavailable" : item.metadata.updated_days_ago < 0 ? "Modification date is in the future" : `Updated ${item.metadata.updated_days_ago} day${item.metadata.updated_days_ago === 1 ? '' : 's'} ago`}</span>
    {/if}
    {#if item.metadata.issues.length}<span class="home-unavailable">Metadata unavailable: {item.metadata.issues.join(', ')}</span>{/if}
    {#if item.summary?.kind === 'project'}
      {#if !item.summary.available}<span class="home-unavailable">Summary unavailable</span>
      {:else if item.summary.total === 0}<span>No tasks</span>
      {:else}<span>{item.summary.pending} pending · {item.summary.overdue} overdue · {item.summary.done}/{item.summary.total} complete</span><span class="home-progress"><progress max="100" value={item.summary.progress_percent ?? 0} aria-label={`Progress for ${item.entity.title}`}></progress>{item.summary.progress_percent}%</span>{/if}
    {:else if item.summary?.kind === 'tag'}
      {#if !item.summary.available}<span class="home-unavailable">Summary unavailable</span>
      {:else}<span>{item.summary.note_count} notes</span>{#if lastNote}<button class="home-context" onclick={() => void onopen(lastNote!.id)}>Latest note: {lastNote.title}</button>{/if}{/if}
    {/if}
    {#if !taskStyle && !noteStyle}{#each visibleContexts as context (context.id)}<button class="home-context" onclick={() => void onopen(context.id)}><AppIcon name={visualIconName(context.icon, context.kind === 'project' ? 'project' : context.kind === 'person' ? 'person' : 'tag')} color={context.icon_color ?? undefined} size={14} />{context.title}{context.archived_at ? " · archived" : ''}</button>{/each}{/if}
    {#if !omitContextId && item.context_total > item.context.length}<span>+{item.context_total - item.context.length} references when opening the original</span>{/if}
  </div>
</article>
