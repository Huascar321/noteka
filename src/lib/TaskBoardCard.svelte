<script lang="ts">
  import AppIcon from './AppIcon.svelte';
  import { entityIcon, entityIconColor } from './entity-appearance';
  import { validCivilDate } from './project-task-calendar';
  import type { BoardCardControls } from './cards-board';
  import type { TaskCardContext } from './task-board';
  import type { Entity } from './contracts.generated';

  let { task, onopen, oncontext, movable = false, moving = false, disabled = false, preview = false, dragging = false, dropBefore = false, onmove, onpointerstart, onclickcapture }: BoardCardControls & {
    task: Entity;
    disabled?: boolean;
    onopen: (task: Entity) => Promise<void>;
    oncontext?: TaskCardContext;
  } = $props();
  let openButton: HTMLButtonElement;
  const payload = $derived(task.payload as Record<string, unknown>);
  const due = $derived(validCivilDate(payload?.due_date) ? payload.due_date : null);
  const formatter = new Intl.DateTimeFormat('en-US', { month: 'short', day: 'numeric', year: 'numeric', timeZone: 'UTC' });

  function startCardPointer(event: PointerEvent) {
    if (movable && !moving && !disabled && event.button === 0 && event.pointerType !== 'touch') event.preventDefault();
    onpointerstart?.(event);
  }

  function moveFromCard(event: MouseEvent | KeyboardEvent) {
    if (!movable || moving || disabled) return;
    event.preventDefault();
    onmove?.(openButton);
  }

  function contextFromCard(event: MouseEvent | KeyboardEvent) {
    if (!oncontext) { moveFromCard(event); return; }
    event.preventDefault();
    if (moving || disabled || preview) return;
    const point = event instanceof MouseEvent ? { x: event.clientX, y: event.clientY } : undefined;
    oncontext(task, openButton, point);
  }
</script>

<!-- svelte-ignore a11y_no_noninteractive_element_interactions (The entire card supports dragging and the card button has keyboard shortcuts.) -->
<article class="project-card task-board-card" class:project-dragging={dragging} class:project-drop-before={dropBefore} class:project-movable={movable && !moving}
  data-entity-id={preview ? undefined : task.id} data-board-card-id={preview ? undefined : task.id}
  onpointerdown={startCardPointer} ondragstart={event => { if (movable) event.preventDefault(); }} oncontextmenu={contextFromCard} {onclickcapture}>
  <button bind:this={openButton} type="button" class="project-card-open" disabled={moving || disabled} onclick={() => void onopen(task)} aria-label={`Open ${task.title}`}
    aria-keyshortcuts={oncontext && movable ? 'Shift+F10 ContextMenu Alt+Enter' : oncontext || movable ? 'Shift+F10 ContextMenu' : undefined}
    onkeydown={event => {
      if (event.key === 'ContextMenu' || (event.shiftKey && event.key === 'F10')) contextFromCard(event);
      else if (oncontext && event.altKey && event.key === 'Enter') moveFromCard(event);
    }}>
    <span class="project-card-title"><AppIcon name={entityIcon(task.kind, task.title, payload)} color={entityIconColor(payload)} size={19} /><span>{task.title}</span></span>
    {#if due}<time class="project-card-empty" datetime={due}>{formatter.format(new Date(`${due}T12:00:00Z`))}</time>{/if}
  </button>
</article>
