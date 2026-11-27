<script lang="ts">
  import { untrack } from 'svelte';
  import AppIcon from './AppIcon.svelte';
  import ProjectTaskRow from './ProjectTaskRow.svelte';
  import ProjectTaskBoard from './ProjectTaskBoard.svelte';
  import ProjectTaskCalendar from './ProjectTaskCalendar.svelte';
  import { slidingTabs } from './sliding-tabs';
  import { TASK_BOARD_LABELS, TASK_BOARD_STATES, updateTaskState, taskStateOf, type TaskCardContext, type TaskState } from './task-board';
  import type { Entity } from './contracts.generated';

  type View = 'list' | 'board' | 'calendar';
  let { tasks, workspace, timezone, label = 'Tasks', initialView = 'list', partial = false, busy = false, stale = false, createDisabled = false, createHintId, onopen, oncreate, onchanged, oncardcontext }: {
    tasks: Entity[]; workspace: string; timezone: string; label?: string; initialView?: View;
    partial?: boolean; busy?: boolean; stale?: boolean; createDisabled?: boolean; createHintId?: string;
    onopen: (task: Entity) => Promise<void>; oncreate: (seed?: Record<string, unknown>) => void;
    onchanged: () => Promise<void>;
    oncardcontext?: TaskCardContext;
  } = $props();

  const isSubtasks = $derived(label === 'Sub-Tasks');
  const taskGroups = $derived([
    ...TASK_BOARD_STATES.map(key => ({ key, label: TASK_BOARD_LABELS[key], items: tasks.filter(task => taskStateOf(task) === key) })),
    { key: 'unknown', label: 'Status unavailable', items: tasks.filter(task => taskStateOf(task) === null) },
  ]);
  let view = $state<View>(untrack(() => initialView));
  let movingId = $state('');
  let boardMoving = $state(false);
  let taskError = $state('');
  const disabled = $derived(busy || stale || createDisabled || movingId !== '');

  async function applyTaskState(task: Entity, state: TaskState) {
    if (!workspace || movingId) return;
    movingId = task.id;
    taskError = '';
    try {
      if (await updateTaskState(workspace, task, state)) await onchanged();
    } catch (error) {
      taskError = error instanceof Error ? error.message : 'Could not update the task status.';
      try { await onchanged(); } catch {}
    } finally { movingId = ''; }
  }
  function createTask(state?: TaskState) { oncreate(state ? { state } : undefined); }
</script>

<section class="project-content-section" class:subtask-views={isSubtasks} aria-label={isSubtasks ? 'Sub-Tasks' : 'Project Tasks'}>
  <header><h2 tabindex="-1">{label}</h2>
    <button class="primary glass-action" aria-label={isSubtasks ? 'New subtask' : 'New task in this project'} aria-describedby={createHintId} disabled={disabled || boardMoving} onclick={() => createTask()}><AppIcon name="plus" size={16} />New</button>
  </header>
  <div class="project-task-views" use:slidingTabs role="group" aria-label={isSubtasks ? 'Subtask views' : 'Project task views'}>
    <button class:active={view === 'list'} aria-pressed={view === 'list'} disabled={boardMoving} onclick={() => view = 'list'}><AppIcon name="list" size={15} />List</button>
    <button class:active={view === 'board'} aria-pressed={view === 'board'} disabled={boardMoving} onclick={() => view = 'board'}><AppIcon name="columns" size={15} />Board</button>
    <button class:active={view === 'calendar'} aria-pressed={view === 'calendar'} disabled={boardMoving} onclick={() => view = 'calendar'}><AppIcon name="calendar" size={15} />Calendar</button>
  </div>
  {#if view === 'list'}
    {#if taskError}<p class="error" role="alert">{taskError}</p>{/if}
    {#each taskGroups as group (group.key)}
      {#if group.items.length}
        <details class="project-task-group" open={group.key !== 'done'}><summary><span class="project-task-state" data-state={group.key}>{group.label}</span><span>{group.items.length}</span></summary>
          {#each group.items as task (task.id)}<ProjectTaskRow {task} {disabled} {onopen} ontoggle={applyTaskState} />{/each}
        </details>
      {/if}
    {/each}
    {#if !busy && !tasks.length}<p class="project-context-message">{isSubtasks ? 'No subtasks.' : partial ? 'No Tasks in the loaded relations. You can load more.' : 'No related Tasks.'}</p>{/if}
  {:else if view === 'board'}
    <ProjectTaskBoard {tasks} {workspace} label={isSubtasks ? 'Subtask board' : 'Project task board'} {partial} {disabled} {createHintId} bind:moving={boardMoving} {onopen} {onchanged} {oncardcontext} oncreate={createTask} />
  {:else}
    <ProjectTaskCalendar {tasks} {timezone} {partial} {disabled} {createHintId} {onopen} oncreate={date => oncreate({ due_date: date })} />
  {/if}
  {#if view !== 'board'}<button class="project-add-row" disabled={disabled} aria-describedby={createHintId} onclick={() => createTask()}><AppIcon name="plus" size={16} />New task</button>{/if}
</section>
