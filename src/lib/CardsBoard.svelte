<script lang="ts" generics="Item, State extends string">
  import { onDestroy, type Snippet } from 'svelte';
  import AppIcon from './AppIcon.svelte';
  import { liquidSurface, liquidTransition } from './liquid-overlay';
  import type { BoardCardControls, BoardItem, BoardPlacement } from './cards-board';

  let { label, columns, items, card, taskBoard = false, unavailableLabel = 'Status unavailable', createLabel, createDisabled = false, createHintId, available = false, moving = $bindable(false), oncreate, onplace, onchanged }: {
    label: string;
    columns: { state: State; label: string }[];
    items: BoardItem<Item, State>[];
    card: Snippet<[Item, BoardCardControls]>;
    taskBoard?: boolean;
    unavailableLabel?: string;
    createLabel: string;
    createDisabled?: boolean;
    createHintId?: string;
    available?: boolean;
    moving?: boolean;
    oncreate: (state: State) => void | Promise<void>;
    onplace: (placement: BoardPlacement<State>, isCurrent: () => boolean) => Promise<boolean>;
    onchanged: () => Promise<void>;
  } = $props();

  type Gesture = { id: number; item: BoardItem<Item, State>; startX: number; startY: number; gripX: number; gripY: number; width: number };
  let root: HTMLElement;
  let pointer: Gesture | null = null;
  let preview = $state.raw<Gesture | null>(null);
  let previewX = $state(0), previewY = $state(0);
  let destination = $state<{ state: State; beforeId: string | null } | null>(null);
  let suppressClick = false;
  let alive = true;
  let dialogId = $state<string | null>(null);
  let moveAnchor = $state<HTMLElement | null>(null);
  let dialogState = $state<State | null>(null);
  let beforeId = $state<string | null>(null);
  let moveError = $state('');
  let message = $state('');
  const titleId = $props.id();
  const dialogItem = $derived(items.find(item => item.id === dialogId));
  const dialogPeers = $derived(items.filter(item => item.state === dialogState && item.id !== dialogId));
  const unavailable = $derived(items.filter(item => !columns.some(column => column.state === item.state)));

  onDestroy(() => { alive = false; moving = false; });
  $effect(() => { if (!available) endDrag(); });

  function modal(node: HTMLDialogElement) {
    const anchor = moveAnchor;
    node.showModal();
    node.querySelector<HTMLElement>('[data-cancel]')?.focus();
    return { destroy() {
      if (anchor?.isConnected) anchor.focus();
      else root?.querySelector<HTMLButtonElement>(taskBoard ? '.project-card-open' : '.project-move-trigger')?.focus();
    } };
  }

  function showPreview(node: HTMLElement) {
    // The top layer keeps viewport coordinates inside scrolling or transformed panes.
    node.showPopover?.();
  }

  function endDrag() { pointer = null; preview = null; destination = null; }

  function startPointer(item: BoardItem<Item, State>, event: PointerEvent) {
    if (!available || moving || pointer || event.button !== 0 || event.pointerType === 'touch') return;
    const rect = (event.currentTarget as HTMLElement).getBoundingClientRect();
    pointer = { id: event.pointerId, item, startX: event.clientX, startY: event.clientY,
      gripX: event.clientX - rect.left, gripY: event.clientY - rect.top, width: rect.width };
  }

  function movePointer(event: PointerEvent) {
    if (!pointer || event.pointerId !== pointer.id) return;
    if (!available || moving || event.buttons !== 1) { endDrag(); return; }
    if (!preview) {
      if (Math.hypot(event.clientX - pointer.startX, event.clientY - pointer.startY) < 6) return;
      const selection = window.getSelection();
      if (selection?.rangeCount && selection.getRangeAt(0).intersectsNode(root)) selection.removeAllRanges();
      preview = pointer;
      moveError = ''; message = '';
    }
    event.preventDefault();
    previewX = event.clientX - pointer.gripX;
    previewY = event.clientY - pointer.gripY;
    const target = document.elementFromPoint(event.clientX, event.clientY);
    const column = target?.closest<HTMLElement>('[data-board-column]');
    const state = columns.find(item => item.state === column?.dataset.boardColumn)?.state;
    if (!column || !state || !root?.contains(column)) { destination = null; return; }
    const card = target?.closest<HTMLElement>('[data-board-card-id]');
    destination = { state, beforeId: card && column.contains(card) ? card.dataset.boardCardId ?? null : null };
  }

  function finishPointer(event: PointerEvent) {
    if (!pointer) { if (suppressClick) window.setTimeout(() => { suppressClick = false; }, 0); return; }
    if (event.pointerId !== pointer.id) return;
    const id = pointer.item.id, started = !!preview, target = destination;
    endDrag();
    if (!started) return;
    suppressClick = true;
    window.setTimeout(() => { suppressClick = false; }, 0);
    if (target && available && !moving) void savePlacement({ id, ...target });
  }

  function cancelClick(event: MouseEvent) {
    if (suppressClick) { event.preventDefault(); event.stopPropagation(); suppressClick = false; }
  }

  function openMove(item: BoardItem<Item, State>, anchor: HTMLButtonElement) {
    if (!available || moving || item.state === null) return;
    moveAnchor = anchor;
    dialogState = item.state;
    const peers = items.filter(peer => peer.state === item.state);
    beforeId = peers[peers.findIndex(peer => peer.id === item.id) + 1]?.id ?? null;
    dialogId = item.id; moveError = '';
  }

  async function savePlacement(placement: BoardPlacement<State>) {
    if (!available || moving) return;
    moving = true; moveError = ''; message = '';
    try {
      const saved = await onplace(placement, () => alive && available);
      if (!alive || !available) return;
      dialogId = null;
      await onchanged();
      if (alive && !saved) message = 'The position did not change.';
    } catch (error) {
      if (alive) {
        moveError = `${error instanceof Error ? error.message : String(error)} Saving was not retried. Review the board before moving again.`;
        await onchanged();
      }
    } finally { if (alive) moving = false; }
  }
</script>

<svelte:window onpointermove={movePointer} onpointerup={finishPointer} onpointercancel={endDrag} onblur={endDrag} onclickcapture={cancelClick}
  onkeydown={(event) => { if (event.key === 'Escape' && preview) { event.preventDefault(); suppressClick = true; endDrag(); } }} />

{#if message}<p class="project-move-status" role="status">{message}</p>{/if}
{#if moveError && !dialogId}<p class="error" role="alert">{moveError}</p>{/if}
<div bind:this={root} class="project-board" class:task-board={taskBoard} class:project-is-dragging={!!preview} role="region" aria-label={label} aria-busy={moving}>
  {#each columns as column (column.state)}
    <section class="project-column" class:task-board-column={taskBoard} class:project-column-destination={destination?.state === column.state}
      data-board-column={column.state} data-project-state={taskBoard ? undefined : column.state} data-task-state={taskBoard ? column.state : undefined} aria-label={column.label}>
      <h3><span class="project-state-pill"><span class="project-state-dot" aria-hidden="true"></span>{column.label}</span></h3>
      <div class="project-column-cards">
        {#each items.filter(item => item.state === column.state) as item (item.id)}
          {@render card(item.value, { movable: available, moving, dragging: preview?.item.id === item.id, dropBefore: destination?.beforeId === item.id,
            onmove: anchor => openMove(item, anchor), onpointerstart: event => startPointer(item, event), onclickcapture: cancelClick })}
        {/each}
      </div>
      <button class="project-new-card" class:task-board-new={taskBoard} disabled={moving || createDisabled}
        aria-label={`${createLabel} in ${column.label}`} aria-describedby={createHintId} onclick={() => void oncreate(column.state)}>
        <AppIcon name="plus" size={16} />{createLabel}
      </button>
    </section>
  {/each}
  {#if unavailable.length}
    <section class="project-column" class:task-board-column={taskBoard} aria-label={unavailableLabel}>
      <h3>{unavailableLabel}</h3>
      {#each unavailable as item (item.id)}{@render card(item.value, {})}{/each}
    </section>
  {/if}
  {#if preview}
    <div class="project-drag-ghost" popover="manual" use:showPreview inert aria-hidden="true"
      style:width={`${preview.width}px`} style:transform={`translate3d(${previewX}px, ${previewY}px, 0)`}
      style:--project-grip={`${preview.gripX}px ${preview.gripY}px`}>
      {@render card(preview.item.value, { preview: true })}
    </div>
  {/if}
</div>
{#if dialogItem && dialogState}
  <dialog use:modal class="modal project-move-dialog glass-popup" use:liquidSurface={{ anchor: () => moveAnchor }} in:liquidTransition|global out:liquidTransition|global aria-labelledby={titleId}
    oncancel={(event) => { event.preventDefault(); if (!moving) dialogId = null; }}>
    <form onsubmit={(event) => { event.preventDefault(); if (dialogId && dialogState) void savePlacement({ id: dialogId, state: dialogState, beforeId }); }}>
      <h3 id={titleId}>Move {dialogItem.title}</h3>
      <label>Status<select aria-label="Destination status" value={dialogState} disabled={moving} onchange={(event) => { dialogState = event.currentTarget.value as State; beforeId = null; }}>{#each columns as column}<option value={column.state}>{column.label}</option>{/each}</select></label>
      <label>Position<select aria-label="Destination position" value={beforeId ?? ''} disabled={moving} onchange={(event) => beforeId = event.currentTarget.value || null}>{#each dialogPeers as peer}<option value={peer.id}>Before {peer.title}</option>{/each}<option value="">At the end</option></select></label>
      {#if moveError}<p class="error" role="alert">{moveError}</p>{/if}
      <div class="actions"><button class="glass-secondary" type="button" data-cancel disabled={moving} onclick={() => dialogId = null}>Cancel</button><button class="primary glass-action" disabled={moving || !available}>{moving ? 'Saving…' : 'Move'}</button></div>
    </form>
  </dialog>
{/if}
