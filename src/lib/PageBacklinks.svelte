<script lang="ts">
  import { tick, untrack } from 'svelte';
  import { operate } from './api';
  import AppIcon from './AppIcon.svelte';
  import { entityIcon, entityIconColor } from './entity-appearance';
  import { liquidSurface, liquidTransition } from './liquid-overlay';
  import { relationPopupPosition } from './relation-popup-position';
  import { sectionInfo } from './navigation';
  import type { BacklinkSource, Contract } from './contracts.generated';

  let { workspace, entityId, visible, refreshVersion, onopen }: {
    workspace: string; entityId: string; visible: boolean; refreshVersion: number;
    onopen: (source: BacklinkSource) => Promise<void>;
  } = $props();

  const popupId = $props.id();
  let trigger = $state<HTMLButtonElement>();
  let popup = $state<HTMLDivElement>();
  let opened = $state(false);
  let result = $state.raw<Contract['backlinks']>({ total: 0, items: [], next_cursor: null });
  let busy = $state(false);
  let error = $state('');
  let position = $state({ left: 12, top: 12, width: 320, maxHeight: 320 });
  let request: AbortController | undefined;
  const anchor = () => trigger;

  async function load(append = false) {
    request?.abort();
    const current = request = new AbortController();
    const cursor = append ? result.next_cursor : null;
    busy = true; error = '';
    try {
      const page = await operate<Contract['backlinks']>({
        operation: 'document.backlinks', input: { entity_id: entityId, cursor, limit: 30 },
      }, workspace, { signal: current.signal });
      if (current.signal.aborted) return;
      const items = append ? [...new Map([...result.items, ...page.items].map(item => [item.id, item])).values()] : page.items;
      result = { ...page, items };
    } catch {
      if (!current.signal.aborted) error = 'Could not load backlinks.';
    } finally {
      if (!current.signal.aborted) { busy = false; await tick(); positionPopup(); }
    }
  }

  function positionPopup() {
    if (!opened || !trigger || !popup || popup.inert) return;
    const pane = trigger.closest('.workspace-tab-panel');
    const next = relationPopupPosition(trigger, popup.scrollHeight, 320, pane?.getBoundingClientRect());
    if (next) position = next;
    else opened = false;
  }

  function close(restoreFocus = false) {
    opened = false;
    if (restoreFocus) trigger?.focus({ preventScroll: true });
  }

  async function toggle() {
    if (opened) { close(true); return; }
    opened = true;
    void load();
    await tick();
    positionPopup();
    (popup?.querySelector<HTMLButtonElement>('.relation-picker-item') ?? popup)?.focus({ preventScroll: true });
  }

  function handleKeys(event: KeyboardEvent) {
    if (!opened || !popup || event.isComposing) return;
    if (event.key === 'Escape') { event.preventDefault(); close(true); return; }
    if (!['ArrowDown', 'ArrowUp', 'Home', 'End'].includes(event.key)) return;
    const buttons = [...popup.querySelectorAll<HTMLButtonElement>('button:not(:disabled)')];
    if (!buttons.length) return;
    event.preventDefault();
    const current = buttons.indexOf(document.activeElement as HTMLButtonElement);
    const index = event.key === 'Home' ? 0 : event.key === 'End' ? buttons.length - 1
      : event.key === 'ArrowDown' ? (current + 1) % buttons.length : current <= 0 ? buttons.length - 1 : current - 1;
    buttons[index]?.focus();
  }

  function outside(event: PointerEvent) {
    if (opened && event.target instanceof Node && !trigger?.contains(event.target) && !popup?.contains(event.target)) close();
  }

  $effect(() => {
    refreshVersion;
    if (!visible) { close(); return; }
    untrack(() => { void load(); });
    return () => request?.abort();
  });

  $effect(() => {
    if (!opened) return;
    function onScroll(event: Event) { if (event.target instanceof Node && !popup?.contains(event.target)) positionPopup(); }
    document.addEventListener('scroll', onScroll, true);
    return () => document.removeEventListener('scroll', onScroll, true);
  });
</script>

<svelte:window onpointerdown={outside} onresize={positionPopup}
  onkeydown={event => { if (event.key === 'Escape' && !event.defaultPrevented) handleKeys(event); }} />

{#if result.total || opened}
  <div class="page-backlinks">
    <button bind:this={trigger} class="relation-more backlink-trigger" type="button" aria-haspopup="dialog"
      aria-controls={opened ? popupId : undefined} aria-expanded={opened} onclick={toggle} onkeydown={handleKeys}>
      <span class="backlink-arrow"><AppIcon name="arrow-up-right" size={13} /></span>
      {result.total} {result.total === 1 ? 'backlink' : 'backlinks'}
    </button>
    {#if opened}
      <div bind:this={popup} id={popupId} class="relation-picker glass-menu backlink-menu" role="dialog" aria-label="Linked to this page"
        tabindex="-1" onkeydown={handleKeys} use:liquidSurface={{ anchor }} in:liquidTransition|global out:liquidTransition|global
        style:left={`${position.left}px`} style:top={`${position.top}px`} style:width={`${position.width}px`} style:max-height={`${position.maxHeight}px`}>
        <div class="relation-picker-message backlink-heading">Linked to this page</div>
        <div class="relation-picker-results" aria-busy={busy}>
          {#each result.items as item (item.id)}
            <button class="relation-picker-item backlink-item" type="button" onclick={() => { close(true); void onopen(item); }}>
              <AppIcon name={entityIcon(item.kind, item.title, item)} color={entityIconColor(item)} size={16} />
              <span class="backlink-title" title={item.title}>{item.title}</span>
              <small>{sectionInfo(item.kind).label}</small>
            </button>
          {/each}
          {#if error}<p class="relation-picker-message error" role="alert">{error}</p>{/if}
          {#if result.next_cursor}<button class="relation-picker-more" type="button" disabled={busy} onclick={() => void load(true)}>Load more</button>
          {:else if !busy && !error && !result.items.length}<p class="relation-picker-message">No backlinks</p>{/if}
        </div>
      </div>
    {/if}
  </div>
{/if}
