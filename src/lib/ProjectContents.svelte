<script lang="ts">
  import { noteTypeLabels as types } from './note-types';
  import AppIcon from './AppIcon.svelte';
  import TaskViews from './TaskViews.svelte';
  import { entityIcon, entityIconColor } from './entity-appearance';
  import type { Entity } from './contracts.generated';

  let { items, workspace, timezone, hasMore = false, busy = false, stale = false, notice = '', error = '', createDisabled = false, onopen, oncreate, onchanged, onmore, onretry }: {
    items: Entity[]; workspace: string; timezone: string; hasMore?: boolean; busy?: boolean; stale?: boolean; notice?: string; error?: string; createDisabled?: boolean;
    onopen: (entity: Entity) => Promise<void>; oncreate: (kind: 'task' | 'note', seed?: Record<string, unknown>) => void;
    onchanged: () => Promise<void>; onmore: () => void; onretry: () => void;
  } = $props();
  const tasks = $derived(items.filter(item => item.kind === 'task'));
  const notes = $derived(items.filter(item => item.kind === 'note' && !(item.payload as Record<string, unknown>)?.goal && !(item.payload as Record<string, unknown>)?.milestone));
</script>

<div class="project-contents" aria-busy={busy}>
  {#if busy}<p role="status" class="project-context-message">Loading relations…</p>{/if}
  {#if error}<p role="alert" class="error">{error}</p><button onclick={onretry}>Retry relations</button>{/if}
  {#if stale}<p role="status" class="project-context-message">{busy ? 'Updating; showing previous results.' : 'Showing previous results; they may be out of date.'}</p>{/if}
  {#if notice && !busy}<p role="status" class="project-context-message">{notice}</p>{/if}
  <TaskViews {tasks} {workspace} {timezone} partial={hasMore} {busy} {stale} {createDisabled}
    {onopen} {onchanged} oncreate={seed => oncreate('task', seed)} />
  <section aria-label="Project Notes" class="project-content-section">
    <header><h2>Notes</h2><button class="primary glass-action" aria-label="New note in this project" disabled={createDisabled} onclick={() => oncreate('note')}><AppIcon name="plus" size={16} />New</button></header>
    <div class="project-content-view"><span><AppIcon name="file-text" size={15} />Project</span></div>
    {#each notes as item (item.id)}{@const type = (item.payload as Record<string,unknown>)?.note_type}<button class="project-content-row" onclick={() => void onopen(item)}><AppIcon name={entityIcon(item.kind,item.title,item.payload)} color={entityIconColor(item.payload)} size={17} /><span>{item.title}</span>{#if typeof type === 'string'}<small class="property-chip">{types[type] ?? type}</small>{/if}</button>{/each}
    {#if !busy && !error && !notes.length}<p class="project-context-message">{hasMore ? "No Notes in the loaded relations. You can load more." : "No related Notes."}</p>{/if}
    <button class="project-add-row" disabled={createDisabled} onclick={() => oncreate('note')}><AppIcon name="plus" size={16} />New note</button>
  </section>
  {#if hasMore}<div class="project-context-footer"><span>Sections show loaded relations.</span><button disabled={busy || stale} onclick={onmore}><AppIcon name="arrow-down" size={15} />Load more relations</button></div>{/if}
</div>
