<script lang="ts">
  import { onMount, tick } from 'svelte';
  import { operate } from './api';
  import HomeTaskSection from './HomeTaskSection.svelte';
  import { HomeReader, type HomeReadState } from './home-reads';
  import { ReadQueue } from './embedded-reads';
  import { captureRefreshFocus, restoreRefreshFocus } from './refresh-focus';
  import type { HomePage, HomeView, HomeGroup, EntityKind, ContextLink } from './contracts.generated';
  let { workspace, initialView, active = true, blocked = false, error = '', onopen, oncreate, onhome }: {
    workspace: string; initialView?: HomeView; active?: boolean; blocked?: boolean; error?: string;
    onopen: (id: string) => Promise<void>;
    oncreate: (kind: EntityKind, context?: ContextLink, seed?: Record<string, unknown>) => Promise<void>;
    onhome: () => Promise<void>;
  } = $props();
  let taskState = $state<HomeReadState>();
  let root: HTMLElement;
  const queue = new ReadQueue(2);
  let tasks: HomeReader | undefined;
  onMount(() => {
    tasks = new HomeReader(initialView ?? 'tasks_projects_in_progress', queue, (query, signal) => operate<HomePage>({ operation: 'home.query', input: query }, workspace, { signal }), state => taskState = state, 10, true, { tasks_calendar_week:100, tasks_calendar_month:100, tasks_scheduled:14, tasks_no_due:14, tasks_pending:14 });
    void tasks.load();
    window.addEventListener('keydown', refreshKeydown, true);
    return () => { tasks?.dispose(); window.removeEventListener('keydown', refreshKeydown, true); };
  });
  function load(view?: HomeView, next = false, date?: string) {
    const page = tasks?.state.page;
    return tasks?.load(view, next ? page?.next_cursor ?? undefined : undefined, next ? page?.date : date) ?? Promise.resolve();
  }
  export function refreshTodayTasks() {
    if (tasks?.state.view === 'tasks_projects_in_progress') void tasks.load();
  }
  export async function refreshPanel() {
    const focused = captureRefreshFocus(root);
    await load();
    await tick(); restoreRefreshFocus(focused);
  }
  function refreshKeydown(event: KeyboardEvent) {
    if (!active || event.defaultPrevented) return;
    const commandR = (event.metaKey || event.ctrlKey) && event.key.toLowerCase() === 'r';
    const f5 = event.key === 'F5' && !event.metaKey && !event.ctrlKey;
    if (event.altKey || event.shiftKey || (!commandR && !f5)) return;
    event.preventDefault();
    if (blocked || event.isComposing || event.repeat || document.querySelector('dialog[open]')) return;
    void refreshPanel();
  }
  function createIn(group: HomeGroup) { return oncreate('task', group.project_id ? { kind: 'project', target_id: group.project_id } : undefined); }
</script>

<main class="tasks-page" aria-label="Tasks page" aria-keyshortcuts="Meta+R Control+R F5" bind:this={root}>
  <div class="tasks-page-content">
    {#if error}<p class="error" role="alert">{error}</p>{/if}
    <HomeTaskSection pageMode {workspace} onchanged={refreshPanel} readState={taskState} onview={(view) => load(view)} ondate={(view, date) => load(view, false, date)} onnext={() => load(undefined, true)} onretry={() => tasks?.retry() ?? Promise.resolve()} {onopen} oncreate={(seed) => oncreate('task', undefined, seed)} ongroupcreate={createIn} onnavigate={onhome} />
  </div>
</main>
