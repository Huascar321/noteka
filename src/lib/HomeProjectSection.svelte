<script lang="ts">
  import QuickNavMenu from './QuickNavMenu.svelte';
  import SectionIcon from './SectionIcon.svelte';
  import AppIcon from './AppIcon.svelte';
  import HomeProjectCard from './HomeProjectCard.svelte';
  import CardsBoard from './CardsBoard.svelte';
  import TaskPageProjectRow from './TaskPageProjectRow.svelte';
  import ProjectDeadlineCalendar from './ProjectDeadlineCalendar.svelte';
  import { homeGroupLabel, type HomeReadState } from './home-reads';
  import HomeReadStatus from './HomeReadStatus.svelte';
  import type { HomeView, HomeGroup, ProjectState } from './contracts.generated';
  import { boardIsComplete, moveProject, type ProjectPlacement } from './project-board';
  import { slidingTabs } from './sliding-tabs';
  let { workspace, active = true, readState, onview, onnext, onretry, onopen, oncreate, onnavigate, onmoved, standalone = false, ongroupcreate }: {
    standalone?: boolean; ongroupcreate?: (group: HomeGroup) => Promise<void>;
    workspace: string; active?: boolean; onmoved: () => Promise<void>;
    readState?: HomeReadState; onview: (view?: HomeView) => Promise<void>; onnext: () => Promise<void>;
    onretry: () => Promise<void>; onopen: (id: string) => Promise<void>;
    oncreate: (seed?: Record<string, unknown>) => Promise<void>; onnavigate: () => Promise<void>;
  } = $props();
  const views: { id: HomeView; label: string; icon: string }[] = [
    { id: 'projects_board', label: 'Board', icon: 'columns' },
    { id: 'projects_active', label: 'Active', icon: 'forward' },
    { id: 'projects_planned', label: 'Planned', icon: 'briefcase' },
  ];
  const definitions: { state: ProjectState; label: string }[] = [
    { state: 'planned', label: 'Planned' }, { state: 'doing', label: 'Doing' },
    { state: 'ongoing', label: 'Ongoing' }, { state: 'done', label: 'Done' }, { state: 'on_hold', label: 'On Hold' },
  ];
  const page = $derived(readState?.page);
  const displayedViews = $derived(standalone ? [
    ...views,
    { id: 'projects_calendar' as HomeView, label: 'Deadlines', icon: 'calendar' },
    { id: 'projects_completed' as HomeView, label: 'Completed', icon: 'circle-check' },
    { id: 'projects_on_hold' as HomeView, label: 'On Hold', icon: 'pause' },
  ] : views);
  const columns = $derived(definitions.filter(c => readState?.view === 'projects_active' ? c.state === 'doing' || c.state === 'ongoing' : readState?.view === 'projects_planned' ? c.state === 'planned' : readState?.view === 'projects_completed' ? c.state === 'done' : readState?.view === 'projects_on_hold' ? c.state === 'on_hold' : true));
  const relationView = $derived(readState?.view === 'projects_by_tag' || readState?.view === 'projects_by_people');
  let moving = $state(false);
  const available = $derived(active && boardIsComplete(page) && !readState?.busy && !readState?.stale);
  const boardItems = $derived(page?.items.map(row => ({
    id: row.entity.id, title: row.entity.title, state: (row.metadata.state ?? null) as ProjectState | null, value: row,
  })) ?? []);
  async function placeProject(placement: ProjectPlacement, isCurrent: () => boolean) {
    if (!page) return false;
    return moveProject(workspace, page, placement, () => isCurrent() && active && readState?.view === 'projects_board');
  }
  function create(state: ProjectState = 'planned') { return oncreate({ state }); }
</script>

<section class="home-section home-tasks home-projects" class:tasks-page-section={standalone} data-home-section="project" aria-label="Projects" aria-busy={readState?.busy ?? true}>
  {#if standalone}
    <header class="tasks-page-heading"><span class="tasks-page-emblem" aria-hidden="true"><SectionIcon section="project" size={68} /></span><h1>Projects</h1></header>
    <nav class="tasks-page-nav" aria-label="Projects quick navigation"><QuickNavMenu>{#each displayedViews as view}<button disabled={moving} onclick={() => void onview(view.id)}>{view.label}</button>{/each}</QuickNavMenu><span aria-hidden="true">|</span><button aria-pressed={readState?.view === 'projects_by_tag'} disabled={moving} onclick={() => void onview('projects_by_tag')}>By Tag</button><span aria-hidden="true">|</span><button aria-pressed={readState?.view === 'projects_by_people'} disabled={moving} onclick={() => void onview('projects_by_people')}>By People</button></nav>
  {:else}<header><h2><span class="task-heading-icon project-heading-icon" aria-hidden="true"><SectionIcon section="project" size={31} /></span><button onclick={() => void onnavigate()}>Projects</button></h2></header>{/if}
  <div class="task-view-toolbar">
    <div class="home-tabs task-view-tabs" use:slidingTabs role="group" aria-label="Projects views">{#each displayedViews as view}<button class:active={readState?.view === view.id} aria-pressed={readState?.view === view.id} disabled={moving} onclick={() => void onview(view.id)}><AppIcon name={view.icon} size={16} /><span>{view.label}</span></button>{/each}</div>
    <div class="task-view-actions"><HomeReadStatus state={readState} updating />
      <div class="glass-tool-group" role="group" aria-label="Projects tools"><button class="task-icon-action" aria-label="Refresh Projects" title="Refresh Projects" disabled={readState?.busy || moving} onclick={() => void onview()}><AppIcon name="refresh" size={16} /></button>
      </div><button class="task-new primary" disabled={moving} onclick={() => void create()}><AppIcon name="plus" size={16} />New</button>
    </div>
  </div>
  {#if readState?.busy && !page}<p role="status" class="task-read-status">Loading Projects…</p>{/if}
  {#if readState?.error}<p class="error" role="alert">Read failed: {readState.error}</p><button onclick={() => void onretry()}>Retry Projects</button>{/if}
  <HomeReadStatus state={readState} />
  {#if page}
    {#if page.unavailable_count}<p class="home-unavailable">{page.unavailable_count} projects with uninterpretable metadata for this view.</p>{/if}
    {#if readState?.view === 'projects_board' && !boardIsComplete(page)}<p class="home-unavailable">To move cards, the board must show all its projects (up to 100) with available metadata.</p>{/if}
    {#if standalone && readState?.view !== 'projects_board'}
      <div class="task-page-project-list">
        {#if relationView}
          <div class="project-relation-heading"><AppIcon name={readState?.view === 'projects_by_tag' ? 'tag' : 'person'} size={17} /><h2>{readState?.view === 'projects_by_tag' ? 'By Tag' : 'By People'}</h2></div>
          {#each page.groups as group (group.key)}
            <div class="group-open-shell">
              <details open class="project-relation-group" data-related-id={group.related_entity?.id}>
                <summary>{#if group.related_entity}<span class="project-relation-title"><AppIcon name={group.related_entity.icon ?? (group.related_entity.kind === 'tag' ? 'tag' : 'person')} color={group.related_entity.icon_color ?? undefined} size={20} /><span>{homeGroupLabel(group, readState?.view)}{group.related_entity.archived_at ? " · archived" : ''}</span></span>{:else}<span>{homeGroupLabel(group, readState?.view)}</span>{/if}<span class="task-group-count" title="Projects on this page">{group.entity_ids.length}</span></summary>
                {#each group.entity_ids as id (id)}{@const row = page.items.find(item => item.entity.id === id)}{#if row}<TaskPageProjectRow item={row} {onopen} showState />{/if}{/each}
                <button class="home-new task-add-row" aria-label={`New page in ${homeGroupLabel(group, readState?.view)}`} onclick={() => void (ongroupcreate ? ongroupcreate(group) : create())}><AppIcon name="plus" size={16} />New page</button>
              </details>
              {#if group.related_entity}<button class="group-open" aria-label={`Open ${homeGroupLabel(group, readState?.view)}`} title={`Open ${homeGroupLabel(group, readState?.view)}`} onclick={() => { if (group.related_entity) void onopen(group.related_entity.id); }}><AppIcon name="arrow-up-right" size={15} /></button>{/if}
            </div>
          {/each}
          {#if !page.items.length}<p class="home-empty">No projects in this view.</p>{/if}
        {:else if readState?.view === 'projects_calendar'}
          <ProjectDeadlineCalendar items={page.items} date={page.date} partial={!!page.next_cursor} disabled={!!readState?.busy || moving} {onopen} oncreate={(date) => void oncreate({ state:'planned', end_date:date })} />
        {:else}
          {#each columns as column (column.state)}
            {@const rows = page.items.filter(row => row.metadata.state === column.state)}
            <details open class="task-page-project-group" data-project-state={column.state}>
              <summary><span class="project-state-pill"><span class="project-state-dot" aria-hidden="true"></span>{column.label}</span><span class="task-group-count" title="Projects on this page">{rows.length}</span></summary>
              {#each rows as row (row.entity.id)}<TaskPageProjectRow item={row} {onopen} />{/each}
              {#if !rows.length}<p class="home-empty">No projects in this view.</p>{/if}
              <button class="home-new task-add-row" onclick={() => void create(column.state)}><AppIcon name="plus" size={16} />New page</button>
            </details>
          {/each}
          {#each page.items.filter(row => !definitions.some(c => c.state === row.metadata.state)) as row (row.entity.id)}<TaskPageProjectRow item={row} {onopen} />{/each}
        {/if}
      </div>
    {:else}
      <CardsBoard label="Projects board" unavailableLabel="Status unavailable" {columns} items={boardItems} createLabel="New page" {available} bind:moving
        oncreate={create} onplace={placeProject} onchanged={onmoved}>
        {#snippet card(item, controls)}<HomeProjectCard {item} {onopen} {...controls} />{/snippet}
      </CardsBoard>
    {/if}
    {#if page.next_cursor}<footer class="section-row-footer"><button class="section-row-action" disabled={readState?.busy || readState?.stale || moving} onclick={() => void onnext()}><AppIcon name="arrow-down" size={15} />Load more</button></footer>{/if}
  {/if}
</section>
