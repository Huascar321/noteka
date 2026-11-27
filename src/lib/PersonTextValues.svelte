<script lang="ts">
  import { tick } from 'svelte';
  import AppIcon from './AppIcon.svelte';
  import OverflowButton, { previewLimit } from './OverflowButton.svelte';
  import { liquidSurface, liquidTransition } from './liquid-overlay';
  import { relationPopupPosition } from './relation-popup-position';

  let { kind, value, disabled = false, onchange }: {
    kind: 'interests' | 'relationships';
    value: unknown;
    disabled?: boolean;
    onchange: (values: string[]) => void;
  } = $props();

  const interest = $derived(kind === 'interests');
  const label = $derived(interest ? 'Interests' : 'Relations');
  const noun = $derived(interest ? 'interest' : 'relationship');
  const items = $derived(Array.isArray(value) ? value : []);
  const editable = $derived(value == null || (Array.isArray(value) && items.every(item => typeof item === 'string')));
  const entries = $derived(items.flatMap((item, index) => typeof item === 'string' ? [{ item, index }] : []));
  let text = $state('');
  let error = $state('');
  let query = $state('');
  let open = $state(false);
  let root: HTMLDivElement;
  let input: HTMLInputElement;
  let search = $state<HTMLInputElement>();
  let panel = $state<HTMLDivElement>();
  let position = $state({ left: 12, top: 12, width: 320, maxHeight: 320 });
  const visible = $derived(entries.filter(({ item }) => item.toLowerCase().includes(query.trim().toLowerCase())));

  function add() {
    if (disabled || !editable) return;
    const term = text.trim();
    if (!term) return;
    if (interest) {
      if (new TextEncoder().encode(term).length > 128 || /[\u0000-\u001f\u007f-\u009f]/.test(term)) { error = 'Use at most 128 UTF-8 bytes without control characters.'; return; }
      if (items.includes(term)) { error = 'This interest is already listed.'; return; }
      if (items.length >= 32) { error = 'A person can have at most 32 interests.'; return; }
      onchange([...items, term]);
    } else {
      const labels = term.split(',').map(item => item.trim()).filter(Boolean);
      if (!labels.length) return;
      onchange([...new Set([...items, ...labels])]);
    }
    text = ''; error = '';
  }

  const anchor = () => root?.querySelector<HTMLButtonElement>('.relation-more') ?? input;

  function place() {
    if (!open || !panel) return;
    const next = relationPopupPosition(anchor(), panel.offsetHeight, 320);
    if (next) position = next;
    else open = false;
  }

  function close(restoreFocus: boolean) {
    open = false;
    if (restoreFocus) void tick().then(() => anchor()?.focus({ preventScroll: true }));
  }

  async function toggle() {
    if (open) { close(true); return; }
    query = '';
    open = true;
    await tick();
    place();
    if (open) search?.focus({ preventScroll: true });
  }

  async function remove(index: number, fromPopup: boolean) {
    if (disabled || !editable) return;
    const row = (fromPopup ? visible : entries).findIndex(entry => entry.index === index);
    onchange(items.filter((_, i) => i !== index));
    error = '';
    await tick();
    const scope = fromPopup ? panel : root.querySelector('.person-value-preview');
    const buttons = scope?.querySelectorAll<HTMLButtonElement>('.relation-remove');
    const next = buttons?.[Math.min(row, buttons.length - 1)];
    (next ?? (fromPopup ? search : input))?.focus();
  }

  function keys(event: KeyboardEvent) {
    if (!open || event.isComposing || event.key !== 'Escape') return;
    event.preventDefault();
    event.stopPropagation();
    close(true);
  }

  $effect(() => { if (disabled) open = false; });
  $effect(() => {
    if (!open) return;
    entries.length;
    void tick().then(place);
  });
  $effect(() => {
    if (!open) return;
    const outside = (event: PointerEvent) => {
      if (event.target instanceof Node && !panel?.contains(event.target) && !anchor()?.contains(event.target)) close(false);
    };
    const scroll = (event: Event) => {
      if (event.target instanceof Node && !panel?.contains(event.target)) place();
    };
    document.addEventListener('pointerdown', outside, true);
    document.addEventListener('scroll', scroll, true);
    window.addEventListener('resize', place);
    return () => {
      document.removeEventListener('pointerdown', outside, true);
      document.removeEventListener('scroll', scroll, true);
      window.removeEventListener('resize', place);
    };
  });
</script>

{#snippet removeButton(item: string, index: number, fromPopup: boolean)}
  <button type="button" class="relation-remove" disabled={!editable || disabled} aria-label={`Remove ${noun} ${item}`} onclick={() => void remove(index, fromPopup)}><AppIcon name="close" size={12} /></button>
{/snippet}

<svelte:window onkeydown={keys} />
<div bind:this={root} class="person-text-values" class:person-interests={interest} role="group" aria-label={label}>
  <span>{label}</span>
  <div class="person-value-preview">
    {#each entries.slice(0, previewLimit) as { item, index } (index)}
      <span class="person-value-chip"><span title={item}>{item}</span>{@render removeButton(item, index, false)}</span>
    {/each}
    <OverflowButton total={entries.length} label={kind} expanded={open} {disabled} onshow={toggle} />
  </div>
  <div class="person-value-add">
    <input class="glass-field" aria-label={interest ? 'New interest' : 'Person relationships'} placeholder={interest ? 'Add an interest' : 'Friend, Colleague'}
      bind:this={input} bind:value={text} disabled={!editable || disabled} oninput={() => error = ''}
      onkeydown={event => { if (event.key === 'Enter') { event.preventDefault(); add(); } }} />
    <button type="button" class="glass-secondary" aria-label={`Add ${noun}`} disabled={!editable || disabled || !text.trim()} onclick={add}>Add</button>
  </div>
  {#if !editable}<p class="error">Existing {kind} cannot be interpreted and are preserved.</p>{:else if error}<p class="error" role="alert">{error}</p>{/if}
</div>

{#if open}
  <div bind:this={panel} class="relation-picker person-text-picker glass-menu" role="dialog" aria-label={interest ? 'Interests' : 'Relationship labels'} tabindex="-1"
    use:liquidSurface={{ anchor }} in:liquidTransition|global out:liquidTransition|global onkeydown={keys}
    style:left={`${position.left}px`} style:top={`${position.top}px`} style:width={`${position.width}px`} style:max-height={`${position.maxHeight}px`}>
    <div class="relation-picker-search">
      <AppIcon name="search" size={16} />
      <input bind:this={search} bind:value={query} aria-label={`Search ${kind}`} placeholder={`Search ${kind}…`} maxlength="256" autocomplete="off" />
      <button type="button" class="icon-button" aria-label={`Close ${kind}`} onclick={() => close(true)}><AppIcon name="close" size={14} /></button>
    </div>
    <div class="relation-picker-results">
      {#each visible as { item, index } (index)}
        <div class="relation-picker-row"><span class="person-value-row-name">{item}</span>{@render removeButton(item, index, true)}</div>
      {:else}<p class="relation-picker-message">No {kind} found.</p>{/each}
    </div>
  </div>
{/if}
