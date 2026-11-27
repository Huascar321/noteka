<script lang="ts">
  import { liquidSurface, liquidTransition } from './liquid-overlay';
  import { onMount, tick } from 'svelte';
  import { operate } from './api';
  import AppIcon from './AppIcon.svelte';
  import { entityIcon, entityIconColor } from './entity-appearance';
  import { relationPopupPosition } from './relation-popup-position';
  import type { Contract, Entity, Relation, RelationKind } from './contracts.generated';

  let { workspace, sourceId, kind, anchor, relationships, busy, readOnly, error, onadd, onremove, onclose, onopen, draftSelection }: {
    workspace: string; sourceId: string; kind: RelationKind | 'related-pages'; anchor: () => HTMLElement;
    relationships: { relation: Relation; other: Entity }[]; busy: boolean; error: string;
    readOnly: boolean;
    onadd: (entity: Entity, kind: RelationKind) => Promise<void>;
    onremove: (relation: Relation) => Promise<boolean>; onclose: () => void;
    onopen?: (entity: Entity) => Promise<void>;
    draftSelection?: { ids: string[]; entities: Entity[]; toggle: (entity: Entity) => void; single?: boolean };
  } = $props();
  const labels = { project: 'projects', tag: 'tags', person: 'people', 'related-pages': 'related pages' };
  const kindLabel = $derived(labels[kind]);
  const dialogLabel = $derived(kind === 'related-pages' ? 'Related pages' : onopen ? `Linked ${kindLabel}` : `Edit ${kindLabel}`);
  const searchLabel = $derived(onopen && kind !== 'related-pages' ? `Search linked ${kindLabel}` : `Search ${kindLabel}`);
  let panel: HTMLDivElement;
  let input: HTMLInputElement;
  let query = $state('');
  let results = $state<Entity[]>([]);
  let cursor = $state<string | null>(null);
  let started = $state(false);
  let loading = $state(false);
  let loadError = $state('');
  let generation = 0;
  let position = $state({ left: 12, top: 12, width: 300, maxHeight: 400 });
  const normalized = (text: string) => text.normalize('NFD').replace(/[\u0300-\u036f]/g, '').toLocaleLowerCase().trim();
  const related = $derived(kind === 'related-pages' ? relationships : relationships.filter(item => item.other.kind === kind));
  const searchTerm = $derived(normalized(query));
  type VisibleLink = { relation?: Relation; other: Entity };
  const links = $derived<VisibleLink[]>(draftSelection ? draftSelection.entities.map(other => ({ other })) : related);
  const matchingLinks = $derived(links.filter(item => !searchTerm || normalized(item.other.title).includes(searchTerm)));
  const selectedResults = $derived([...new Map(matchingLinks.map(item => [item.other.id, item.other])).values()]);
  const visible = $derived([...selectedResults, ...results.filter(item => !selectedResults.some(selected => selected.id === item.id))]);
  function linked(entity: Entity) { return related.filter(item => item.other.id === entity.id); }
  const linkKey = (item: VisibleLink) => item.relation?.id ?? item.other.id;
  function positionPanel() {
    if (!panel || panel.inert) return;
    const next = relationPopupPosition(anchor(), panel.offsetHeight, onopen ? 320 : Infinity);
    if (next) position = next;
    else onclose();
  }
  async function load(reset: boolean) {
    const entityKind = kind;
    if (entityKind === 'related-pages') return;
    const token = ++generation, term = normalized(query);
    let next = reset ? null : cursor;
    const visited = new Set<string>();
    if (!reset && (!started || !next)) return;
    if (reset) { results = []; cursor = null; started = false; }
    loading = true; loadError = '';
    try {
      do {
        if (next && visited.has(next)) throw new Error('Could not continue loading relations.');
        if (next) visited.add(next);
        const page: Contract['entities'] = await operate({ operation: 'entity.list', input: { kind: entityKind, archived: false, cursor: next, limit: 100 } }, workspace);
        if (token !== generation) return;
        const matches = page.items.filter(entity => entity.id !== sourceId && (!term || normalized(entity.title).includes(term)));
        results = [...results, ...matches.filter(entity => !results.some(existing => existing.id === entity.id))];
        next = page.next_cursor ?? null; cursor = next; started = true;
        if (matches.length || !term || !next) break;
      } while (token === generation);
    } catch (e) {
      if (token === generation) { cursor = next; started = true; loadError = e instanceof Error ? e.message : 'Could not load relations.'; }
    } finally { if (token === generation) loading = false; }
  }
  async function choose(entity: Entity) {
    if (busy) return;
    if (onopen) {
      anchor().focus({ preventScroll: true });
      onclose();
      await onopen(entity);
      return;
    }
    if (draftSelection) {
      if (!entity.archived_at || draftSelection.ids.includes(entity.id)) draftSelection.toggle(entity);
      if (draftSelection.single) { close(); return; }
    } else {
      const links = linked(entity);
      if (links.length) { for (const link of links) if (!await onremove(link.relation)) break; }
      else if (kind !== 'related-pages' && !entity.archived_at) await onadd(entity, kind);
    }
    await tick();
    if (panel?.isConnected) input?.focus();
  }
  async function unlink(item: VisibleLink, button: HTMLButtonElement) {
    if (busy || readOnly) return;
    const index = matchingLinks.findIndex(link => linkKey(link) === linkKey(item));
    button.focus({ preventScroll: true });
    if (item.relation) await onremove(item.relation);
    else draftSelection?.toggle(item.other);
    await tick();
    if (!panel?.isConnected || panel.inert) return;
    if (document.activeElement !== button && document.activeElement !== document.body) return;
    if (button.isConnected && !button.disabled) {
      button.focus({ preventScroll: true });
      return;
    }
    const buttons = panel.querySelectorAll<HTMLButtonElement>('.relation-picker-unlink:not(:disabled)');
    (buttons[Math.min(index, buttons.length - 1)] ?? input)?.focus();
  }
  function close() {
    onclose();
    void tick().then(() => {
      const target = anchor();
      if (target.isConnected) target.focus({ preventScroll: true });
    });
  }
  function keys(event: KeyboardEvent) {
    if (event.isComposing) return;
    if (event.key === 'Escape') { event.preventDefault(); event.stopPropagation(); close(); return; }
    if (!['ArrowDown', 'ArrowUp'].includes(event.key)) return;
    const items = [...panel.querySelectorAll<HTMLButtonElement>('.relation-picker-item:not(:disabled)')];
    if (!items.length) return;
    event.preventDefault();
    const current = items.indexOf(document.activeElement as HTMLButtonElement);
    items[current < 0 ? (event.key === 'ArrowDown' ? 0 : items.length - 1) : (current + (event.key === 'ArrowDown' ? 1 : -1) + items.length) % items.length]?.focus();
  }
  function outside(event: PointerEvent) { if (panel && !panel.inert && !panel.contains(event.target as Node) && !anchor().contains(event.target as Node)) onclose(); }
  $effect(() => {
    if (onopen) {
      related;
      void tick().then(positionPanel);
      return;
    }
    query; kind; sourceId; workspace;
    const timer = setTimeout(() => void load(true), 120);
    return () => { clearTimeout(timer); generation++; };
  });
  onMount(() => {
    void tick().then(() => { positionPanel(); input?.focus(); });
    const scroll = (event: Event) => { if (!(event.target instanceof Node && panel?.contains(event.target))) positionPanel(); };
    document.addEventListener('scroll', scroll, true);
    return () => { generation++; document.removeEventListener('scroll', scroll, true); };
  });
</script>

{#snippet option(entity: Entity, pressed?: boolean)}
  <button type="button" class="relation-picker-item" aria-pressed={pressed} disabled={busy} onclick={() => void choose(entity)}>
    <AppIcon name={entityIcon(entity.kind, entity.title, entity.payload)} color={entityIconColor(entity.payload)} size={16} />
    <span>{entity.title || 'Untitled'}{#if entity.archived_at}<small>Archived</small>{/if}</span>
    {#if pressed}<span aria-hidden="true">✓</span>{/if}
  </button>
{/snippet}

<svelte:window onresize={positionPanel} onpointerdown={outside} onkeydown={event => { if (panel && !panel.inert && event.key === 'Escape' && !event.defaultPrevented && !event.isComposing) { event.preventDefault(); close(); } }} />
<div bind:this={panel} class="relation-picker glass-menu" use:liquidSurface={{ anchor }} in:liquidTransition|global out:liquidTransition|global role="dialog" tabindex="-1" aria-label={dialogLabel} onkeydown={keys} style:left={`${position.left}px`} style:top={`${position.top}px`} style:width={`${position.width}px`} style:max-height={`${position.maxHeight}px`}>
  <div class="relation-picker-search"><AppIcon name="search" size={16} /><input bind:this={input} bind:value={query} aria-label={searchLabel} placeholder={`${searchLabel}…`} maxlength="256" autocomplete="off" /><button type="button" class="icon-button" aria-label="Close relations" onclick={close}><AppIcon name="close" size={14} /></button></div>
  {#if error}<p class="relation-picker-message error" role="alert">{error}</p>{/if}
  <div class="relation-picker-results" aria-label={`${kindLabel} results`} aria-busy={loading}>
    {#if onopen}
      {#each matchingLinks as item (linkKey(item))}
        {@const unlinkLabel = `Unlink ${item.other.title || 'Untitled'}`}
        <div class="relation-picker-row">
          {@render option(item.other)}
          <button type="button" class="relation-remove relation-picker-unlink" aria-label={unlinkLabel} title={unlinkLabel}
            disabled={busy || readOnly} onclick={event => void unlink(item, event.currentTarget)}><AppIcon name="close" size={12} /></button>
        </div>
      {:else}
        <p class="relation-picker-message">No {kind === 'related-pages' ? kindLabel : `linked ${kindLabel}`} found.</p>
      {/each}
    {:else}
      {#each visible as entity (entity.id)}
      {@render option(entity, draftSelection?.ids.includes(entity.id) ?? (linked(entity).length > 0))}
      {/each}
    {/if}
  </div>
  {#if loading}<p class="relation-picker-message" role="status">Searching…</p>{:else if loadError}<p class="relation-picker-message error" role="alert">{loadError}</p><button type="button" class="relation-picker-more" onclick={() => void load(!cursor)}>Retry</button>{:else if started && !visible.length && !cursor}<p class="relation-picker-message">No {kindLabel} found.</p>{/if}
  {#if !loading && cursor}<button type="button" class="relation-picker-more" onclick={() => void load(false)}>Load more {kindLabel}</button>{/if}
</div>
