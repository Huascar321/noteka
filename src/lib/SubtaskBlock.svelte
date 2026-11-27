<script lang="ts">
  import { tick, untrack } from 'svelte';
  import AppIcon from './AppIcon.svelte';
  import TaskViews from './TaskViews.svelte';
  import { operate } from './api';
  import { popoverPosition } from './editor-page-controls';
  import { liquidSurface, liquidTransition } from './liquid-overlay';
  import type { TaskCardContext } from './task-board';
  import type { Contract, Entity } from './contracts.generated';

  let { workspace, timezone, parentId, needsSave = false, disabled = false, onopen, oncreate }: {
    workspace: string;
    timezone: string;
    parentId?: string;
    needsSave?: boolean;
    disabled?: boolean;
    onopen: (task: Entity) => Promise<void>;
    oncreate: (seed: Record<string, unknown>) => void;
  } = $props();

  let tasks = $state<Entity[]>([]);
  let next = $state<string | null>(null);
  let busy = $state(false);
  let error = $state('');
  let controller: AbortController | undefined;
  const tooltipId = $props.id();
  const createHintId = $derived(!parentId || needsSave ? tooltipId : undefined);
  let hovered = $state<HTMLButtonElement | null>(null);
  let tooltip = $state<HTMLElement>();
  let root: HTMLElement;
  let cardMenu = $state.raw<{ task: Entity; anchor: HTMLButtonElement; position: { left: number; top: number } } | null>(null);
  let menuElement = $state<HTMLElement>();
  let deleting = $state(false);
  let deleteError = $state('');

  const openCardMenu: TaskCardContext = (task, anchor, point) => {
    if (disabled || busy || deleting) return;
    hovered = null;
    const origin = point ? { left: point.x, right: point.x, top: point.y, bottom: point.y } : anchor.getBoundingClientRect();
    cardMenu = { task, anchor, position: popoverPosition(origin, 144, 52) };
    void tick().then(() => {
      if (cardMenu?.anchor === anchor) menuElement?.querySelector<HTMLButtonElement>('button')?.focus({ preventScroll: true });
    });
  };

  function closeCardMenu(restoreFocus = false) {
    const anchor = cardMenu?.anchor;
    cardMenu = null;
    if (restoreFocus && anchor?.isConnected) anchor.focus({ preventScroll: true });
  }

  async function deleteSubtask() {
    const selection = cardMenu;
    if (!selection || disabled || busy || deleting) return;
    closeCardMenu(true);
    const { task, anchor } = selection;
    deleting = true;
    deleteError = '';
    try {
      await operate<Entity>({ operation: 'entity.archive', input: { id: task.id, expected_revision: task.revision } }, workspace);
      tasks = tasks.filter(item => item.id !== task.id);
      await load();
    } catch (cause) {
      deleteError = cause instanceof Error ? cause.message : 'Could not delete the subtask.';
      await load();
    } finally {
      deleting = false;
      await tick();
      if (root?.getClientRects().length && (document.activeElement === document.body || document.activeElement === anchor)) {
        (anchor.isConnected ? anchor : root.querySelector<HTMLElement>('.subtask-views > header h2'))?.focus({ preventScroll: true });
      }
    }
  }

  function checkHover(event: PointerEvent) {
    if (event.pointerType === 'touch' || !createHintId) return;
    const target = event.type === 'pointerout' ? event.relatedTarget : event.target;
    hovered = target instanceof Element
      ? target.closest<HTMLButtonElement>(`button:disabled[aria-describedby="${tooltipId}"]`)
      : null;
  }

  $effect(() => {
    const anchor = hovered;
    const tip = tooltip;
    if (!anchor || !tip || !createHintId) return;
    tip.showPopover?.();
    const position = () => {
      const rect = anchor.getBoundingClientRect();
      if (!anchor.isConnected || rect.bottom <= 0 || rect.top >= innerHeight) { hovered = null; return; }
      const left = rect.left + (rect.width - tip.offsetWidth) / 2;
      const above = rect.top - tip.offsetHeight - 7;
      const top = above >= 8 ? above : rect.bottom + 7;
      tip.style.left = `${Math.max(8, Math.min(left, innerWidth - tip.offsetWidth - 8))}px`;
      tip.style.top = `${Math.max(8, Math.min(top, innerHeight - tip.offsetHeight - 8))}px`;
    };
    position();
    document.addEventListener('scroll', position, true);
    window.addEventListener('resize', position);
    return () => {
      document.removeEventListener('scroll', position, true);
      window.removeEventListener('resize', position);
      if (tip.isConnected) tip.hidePopover?.();
    };
  });

  async function load(cursor?: string) {
    if (!parentId) return;
    controller?.abort();
    const current = controller = new AbortController();
    busy = true; error = '';
    try {
      const page = await operate<Contract['entities']>({ operation: 'entity.list', input: { kind: 'task', parent_task_id: parentId, limit: 100, cursor } }, workspace, { signal: current.signal });
      if (current.signal.aborted) return;
      const previous = cursor ? tasks : [];
      tasks = [...previous, ...page.items.filter(task => !previous.some(item => item.id === task.id))];
      next = page.next_cursor ?? null;
    } catch (cause) {
      if (!current.signal.aborted) error = cause instanceof Error ? cause.message : 'Could not load subtasks.';
    } finally { if (!current.signal.aborted) busy = false; }
  }

  function create(seed?: Record<string, unknown>) {
    if (parentId && !disabled) oncreate({ ...seed, parent_task_id: parentId });
  }

  $effect(() => {
    if (!parentId) return;
    untrack(() => { void load(); });
    return () => controller?.abort();
  });
  $effect(() => { if (disabled) closeCardMenu(); });
</script>

<svelte:window onresize={() => closeCardMenu()} onpointerdown={event => {
  if (cardMenu && event.target instanceof Node && !menuElement?.contains(event.target)) closeCardMenu();
}} onkeydown={event => { if (event.key === 'Escape') hovered = null; }} />
<svelte:document onscrollcapture={() => { if (cardMenu) closeCardMenu(); }} />

<!-- svelte-ignore a11y_no_static_element_interactions (Delegates hover for the disabled buttons.) -->
<div bind:this={root} class="subtask-block" aria-busy={busy || deleting} onpointerover={checkHover} onpointerout={checkHover}>
  {#if !parentId}<p class="project-context-message">Save this task to add subtasks.</p>{/if}
  {#if busy}<p class="project-context-message" role="status">Loading subtasks…</p>{/if}
  {#if error}<p class="error" role="alert">{error}</p><button type="button" onclick={() => void load()}>Retry subtasks</button>{/if}
  {#if deleteError}<p class="error" role="alert">{deleteError}</p>{/if}
  <TaskViews {tasks} {workspace} {timezone} label="Sub-Tasks" initialView="board" busy={busy || deleting} stale={!!error}
    partial={!!next} createDisabled={disabled || !parentId} {createHintId} {onopen} oncreate={create} onchanged={load} oncardcontext={openCardMenu} />
  {#if cardMenu}
    <div bind:this={menuElement} class="subtask-card-menu page-actions-menu glass-menu" role="menu" aria-label="Subtask actions" tabindex="-1"
      style:left={`${cardMenu.position.left}px`} style:top={`${cardMenu.position.top}px`}
      use:liquidSurface={{ anchor: () => cardMenu?.anchor }} in:liquidTransition|global out:liquidTransition|global
      onkeydown={event => {
        if (event.key === 'Escape') { event.preventDefault(); event.stopPropagation(); closeCardMenu(true); }
        else if (event.key === 'Tab') closeCardMenu(true);
      }}>
      <button type="button" role="menuitem" tabindex="-1" onclick={() => void deleteSubtask()}>
        <AppIcon name="trash" size={16} /><span>Delete</span>
      </button>
    </div>
  {/if}
  {#if createHintId}
    <div bind:this={tooltip} id={tooltipId} class="subtask-save-tip glass-menu" role="tooltip" popover="manual" hidden={!hovered}>
      Save the parent task before creating subtasks.
    </div>
  {/if}
  {#if next}<button type="button" class="project-add-row" disabled={busy || deleting} onclick={() => { if (next) void load(next); }}><AppIcon name="arrow-down" size={16} />Load more subtasks</button>{/if}
</div>
