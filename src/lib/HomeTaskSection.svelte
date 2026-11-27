<script lang="ts">
  import { liquidSurface, liquidTransition } from './liquid-overlay';
  import SectionIcon from './SectionIcon.svelte';
  import AppIcon from './AppIcon.svelte';
  import HomeRow from './HomeItem.svelte';
  import { homeGroupLabel, type HomeReadState } from './home-reads';
  import HomeReadStatus from './HomeReadStatus.svelte';
  import TaskCalendar from './TaskCalendar.svelte';
  import TaskGroup from './TaskGroup.svelte';
  import { tick } from 'svelte';
  import { operate } from './api';
  import type { HomeView, HomeGroup, EntityRef, HomeItem, Entity } from './contracts.generated';
  import { slidingTabs } from './sliding-tabs';

  let { workspace, readState, onview, ondate, onnext, onretry, onopen, oncreate, ongroupcreate, onnavigate, onchanged, pageMode = false }: {
    workspace: string;
    pageMode?: boolean;
    readState?: HomeReadState; onview: (view?: HomeView) => Promise<void>; ondate: (view: HomeView, date?: string) => Promise<void>; onnext: () => Promise<void>;
    onretry: () => Promise<void>; onopen: (id: string) => Promise<void>; oncreate: (seed?: Record<string, unknown>) => Promise<void>;
    ongroupcreate: (group: HomeGroup) => Promise<void>; onnavigate: () => Promise<void>; onchanged?: () => Promise<void>;
  } = $props();
  const views: { id: HomeView; label: string; icon: string }[] = [
    { id: 'tasks_projects_in_progress', label: 'Today', icon: 'sun' },
    { id: 'tasks_inbox', label: 'Inbox', icon: 'inbox' },
    { id: 'tasks_calendar_week', label: 'Week', icon: 'calendar-week' },
    { id: 'tasks_calendar_month', label: 'Month', icon: 'calendar' },
    { id: 'tasks_scheduled', label: 'Scheduled', icon: 'calendar-clock' },
    { id: 'tasks_no_due', label: 'No Due', icon: 'circle-dot' },
    { id: 'tasks_active_projects', label: 'All Active Projects', icon: 'hammer' },
  ];
  const allView = { id: 'tasks_pending' as const, label: 'All', icon: 'task' };
  const doneView = { id: 'tasks_done' as const, label: 'Done', icon: 'circle-check' };
  const page = $derived(readState?.page);
  const taskDetails = $derived.by(() => {
    switch (readState?.view) {
      case 'tasks_no_due': return 'no-due' as const;
      case 'tasks_projects_in_progress': case 'tasks_inbox': case 'tasks_scheduled': case 'tasks_active_projects': return 'dates' as const;
      default: return undefined;
    }
  });
  const calendarView = $derived(readState?.view === 'tasks_calendar_week' || readState?.view === 'tasks_calendar_month');
  const displayedViews = $derived(pageMode ? [...views, allView, doneView] : [...views, doneView, allView]);
  let moreOpen = $state(false);
  let toggleError = $state('');
  let togglingId = $state('');
  let root: HTMLElement;
  let moreButton = $state<HTMLButtonElement>();
  let morePosition = $state({ left: 0, top: 0 });
  function positionMore() {
    if (!moreButton || !root) return;
    const button = moreButton.getBoundingClientRect(), section = root.getBoundingClientRect();
    morePosition = { left: Math.max(0, Math.min(button.right - 230, innerWidth - 242) - section.left), top: button.bottom - section.top + 6 };
  }
  function toggleMore() { moreOpen = !moreOpen; if (moreOpen) void tick().then(positionMore); }
  function closeMore() { moreOpen = false; moreButton?.focus(); }
  async function toggleTask(item: HomeItem) {
    if (!workspace || togglingId) return;
    togglingId = item.entity.id;
    toggleError = '';
    try {
      await operate<Entity>({
        operation: 'entity.update',
        input: { id: item.entity.id, expected_revision: item.entity.revision, payload: { state: item.metadata.state === 'done' ? 'todo' : 'done' } }
      }, workspace);
      await (onchanged ?? onretry)();
    } catch (e) {
      toggleError = e instanceof Error ? e.message : 'Could not update the task.';
    } finally { togglingId = ''; }
  }
  function projectRef(group: HomeGroup): EntityRef | undefined {
    return page?.items.flatMap(row => row.context).find(ref => ref.id === group.project_id);
  }
</script>

<svelte:window onresize={() => { if (moreOpen) positionMore(); }} onkeydown={(event) => { if (event.key === 'Escape' && moreOpen && root?.contains(document.activeElement)) { event.preventDefault(); closeMore(); } }} onclick={(event) => { if (event.target instanceof Node && root && !root.contains(event.target)) moreOpen = false; }} />

<section class="home-section home-tasks" class:tasks-page-section={pageMode} data-home-section="task" aria-label="Tasks" aria-busy={readState?.busy ?? true} bind:this={root}>
  {#if pageMode}
    <header class="tasks-page-heading"><span class="tasks-page-emblem" aria-hidden="true"><SectionIcon section="task" size={68} /></span><h1>Tasks</h1></header>
  {:else}<header><h2><span class="task-heading-icon" aria-hidden="true"><SectionIcon section="task" size={29} /></span><button onclick={() => void onnavigate()}>Tasks</button></h2></header>{/if}
  <div class="task-view-toolbar">
    <div class="home-tabs task-view-tabs" use:slidingTabs role="group" aria-label="Tasks views">
      {#each displayedViews as view}
        <button class:active={readState?.view === view.id} aria-pressed={readState?.view === view.id} title={view.label} onclick={() => void onview(view.id)}><AppIcon name={view.icon} size={16} /><span>{view.label}</span></button>
      {/each}
    </div>
    <div class="task-view-actions"><HomeReadStatus state={readState} updating />
      <div class="glass-tool-group" role="group" aria-label="Tasks tools"><button class="task-icon-action" aria-label="Refresh Tasks" title="Refresh Tasks" disabled={readState?.busy} onclick={() => void onview()}><AppIcon name="refresh" size={16} /></button>
      {#if pageMode}<button class="task-icon-action" aria-label="More views" title="More views" aria-expanded={moreOpen} onclick={toggleMore} bind:this={moreButton}><AppIcon name="ellipsis" size={16} /></button>{/if}
      </div><button class="task-new primary" onclick={() => void oncreate()}><AppIcon name="plus" size={16} />New</button>
    </div>
  </div>
  {#if pageMode && moreOpen}<div class="task-more-menu glass-menu" use:liquidSurface={{ anchor: () => moreButton }} in:liquidTransition|global out:liquidTransition|global style:left={`${morePosition.left}px`} style:top={`${morePosition.top}px`}><button disabled title="Recurring: coming later"><AppIcon name="refresh" size={15} />Recurring<small>Coming later</small></button><button disabled title="Active Content: coming later"><AppIcon name="file-text" size={15} />Active Content<small>Coming later</small></button></div>{/if}
  {#if readState?.busy && !page}<p role="status" class="task-read-status">Loading Tasks…</p>{/if}
  {#if readState?.error}<p class="error" role="alert">Read failed: {readState.error}</p><button onclick={() => void onretry()}>Retry Tasks</button>{/if}
  {#if toggleError}<p class="error" role="alert">{toggleError}</p>{/if}
  <HomeReadStatus state={readState} />
  {#if page}
    {#if page.unavailable_count}<p class="home-unavailable">{page.unavailable_count} tasks with uninterpretable metadata for this view.</p>{/if}
    {#if calendarView}
      <TaskCalendar items={page.items} date={page.date} mode={readState!.view === 'tasks_calendar_week' ? 'week' : 'month'} busy={!!readState?.busy} {onopen} oncreate={(date) => void oncreate({due_date:date})} ondate={(date) => ondate(readState!.view, date)} />
    {:else if page.groups.length}
      <div class="home-groups task-groups">
        {#each page.groups as group (group.key)}
          <TaskGroup {group} project={projectRef(group)} label={homeGroupLabel(group, readState?.view)} {onopen}>
            {#each group.entity_ids as id (id)}{@const row = page.items.find(item => item.entity.id === id)}{#if row}<HomeRow item={row} {onopen} ontoggle={toggleTask} toggleDisabled={!!readState?.busy || togglingId !== ''} taskStyle {taskDetails} omitContextId={group.project_id ?? undefined} />{/if}{/each}
            {#if !group.entity_ids.length}<p class="home-empty">No tasks on this page.</p>{/if}
            {#if group.key !== 'unavailable'}<button class="home-new task-add-row" onclick={() => void ongroupcreate(group)}><AppIcon name="plus" size={16} />New task</button>{/if}
          </TaskGroup>
        {/each}
      </div>
    {:else}
      <div class="home-rows task-rows">{#each page.items as row (row.entity.id)}<HomeRow item={row} {onopen} ontoggle={toggleTask} toggleDisabled={!!readState?.busy || togglingId !== ''} taskStyle {taskDetails} />{/each}{#if !page.items.length}<p class="home-empty">No Tasks in this view.</p>{/if}</div>
      <button class="home-new task-add-row" onclick={() => void oncreate()}><AppIcon name="plus" size={16} />New task</button>
    {/if}
    {#if page.next_cursor && !calendarView}<footer class="section-row-footer"><button class="section-row-action" disabled={readState?.busy || readState?.stale} onclick={() => void onnext()}><AppIcon name="arrow-down" size={15} />Load more</button></footer>{/if}
  {/if}
</section>
