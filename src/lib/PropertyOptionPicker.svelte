<script lang="ts">
  import { tick } from 'svelte';
  import AppIcon from './AppIcon.svelte';
  import HighPriorityIcon from './HighPriorityIcon.svelte';
  import type { IconName } from './icon-set';
  import { liquidSurface, liquidTransition } from './liquid-overlay';
  import { noteTypeIcons, noteTypes } from './note-types';

  type Choice = { value: string; label: string; icon?: IconName };

  const choices: Record<'status' | 'priority' | 'type', Choice[]> = {
    status: [
      { value: 'todo', label: 'To Do' },
      { value: 'doing', label: 'Doing' },
      { value: 'done', label: 'Done' },
    ],
    priority: [
      { value: 'high', label: 'High' },
      { value: 'normal', label: 'Normal' },
      { value: 'low', label: 'Low' },
    ],
    type: [
      { value: '', label: 'No type', icon: 'circle' },
      ...noteTypes.map(([value, label]) => ({ value, label, icon: noteTypeIcons[value] })),
    ],
  };
  const fields = {
    status: { label: 'Status', name: 'Task status', icon: 'circle' },
    priority: { label: 'Priority', name: 'Task priority', icon: 'arrow-up' },
    type: { label: 'Type', name: 'Note type', icon: 'circle' },
  };

  let { kind, value, disabled = false, onpick }: {
    kind: keyof typeof choices;
    value: string;
    disabled?: boolean;
    onpick: (value: string) => void;
  } = $props();

  const id = $props.id();
  const isStatus = $derived(kind === 'status');
  const field = $derived(fields[kind]);
  const label = $derived(choices[kind].find(choice => choice.value === value)?.label ?? `Unknown ${kind}`);
  let trigger: HTMLButtonElement;
  let menu = $state<HTMLDivElement>();
  let open = $state(false);
  let position = $state({ left: 12, top: 12, maxHeight: 120 });

  function place() {
    if (!open || !menu) return;
    const anchor = trigger.getBoundingClientRect();
    if (!anchor.height || anchor.bottom <= 0 || anchor.top >= innerHeight) {
      close(false);
      return;
    }
    const margin = 12;
    const gap = 6;
    const below = innerHeight - margin - anchor.bottom - gap;
    const above = anchor.top - gap - margin;
    const limit = kind === 'type' ? 320 : Infinity;
    const height = Math.min(limit, menu.scrollHeight + menu.offsetHeight - menu.clientHeight);
    const placeBelow = height <= below || below >= above;
    position = {
      left: Math.max(margin, Math.min(anchor.left, innerWidth - menu.offsetWidth - margin)),
      top: placeBelow ? anchor.bottom + gap : Math.max(margin, anchor.top - gap - height),
      maxHeight: Math.max(0, Math.min(limit, placeBelow ? below : above)),
    };
  }

  function close(restoreFocus: boolean) {
    open = false;
    if (restoreFocus) trigger.focus({ preventScroll: true });
  }

  async function show() {
    if (open || disabled) return;
    open = true;
    await tick();
    if (!open) return;
    place();
    await tick();
    if (open && menu) {
      const selected = menu.querySelector<HTMLButtonElement>('[aria-checked="true"]');
      const option = selected ?? menu.querySelector('button');
      option?.focus({ preventScroll: true });
      if (option) {
        const { top, bottom } = option.getBoundingClientRect();
        const viewport = menu.getBoundingClientRect();
        if (top < viewport.top) menu.scrollTop += top - viewport.top;
        else if (bottom > viewport.bottom) menu.scrollTop += bottom - viewport.bottom;
      }
    }
  }

  function select(next: string) {
    if (!open || disabled) return;
    if (next !== value) onpick(next);
    close(true);
  }

  function triggerKeys(event: KeyboardEvent) {
    if (event.isComposing || !['ArrowDown', 'ArrowUp'].includes(event.key)) return;
    event.preventDefault();
    void show();
  }

  function menuKeys(event: KeyboardEvent) {
    if (!open || !menu || event.isComposing) return;
    if (event.key === 'Escape') {
      event.preventDefault();
      event.stopPropagation();
      close(true);
      return;
    }
    if (!['ArrowDown', 'ArrowUp', 'Home', 'End'].includes(event.key)) return;
    event.preventDefault();
    const items = Array.from(menu.querySelectorAll('button'));
    const current = items.indexOf(document.activeElement as HTMLButtonElement);
    const step = event.key === 'ArrowDown' ? 1 : -1;
    const next = event.key === 'Home' ? 0 : event.key === 'End' ? items.length - 1 : (current + step + items.length) % items.length;
    items[next]?.focus();
  }

  $effect(() => { if (disabled) close(false); });
  $effect(() => {
    if (!open) return;
    const scroll = (event: Event) => {
      if (event.target instanceof Node && !menu?.contains(event.target)) place();
    };
    const outside = (event: PointerEvent) => {
      if (event.target instanceof Node && !trigger.contains(event.target) && !menu?.contains(event.target)) close(false);
    };
    document.addEventListener('scroll', scroll, true);
    document.addEventListener('pointerdown', outside, true);
    window.addEventListener('resize', place);
    return () => {
      document.removeEventListener('scroll', scroll, true);
      document.removeEventListener('pointerdown', outside, true);
      window.removeEventListener('resize', place);
    };
  });
</script>

<div class="task-option-property">
  <span class="task-property-label"><AppIcon name={field.icon} size={14} />{field.label}</span>
  <button type="button" bind:this={trigger} class="task-option-control" class:task-status-control={isStatus} class:task-priority-control={kind === 'priority'} class:note-type-control={kind === 'type'} class:glass-field={!isStatus}
    data-state={isStatus ? value : undefined} data-priority={kind === 'priority' ? value : undefined}
    aria-label={`${field.name}: ${label}`} aria-haspopup="menu" aria-expanded={open} aria-controls={open ? id : undefined}
    {disabled} onclick={() => open ? close(true) : void show()} onkeydown={triggerKeys}
    onpointerdown={() => { if (open) trigger.focus({ preventScroll: true }); }}>
    {#if isStatus}<span class="task-status-dot" data-state={value} aria-hidden="true"></span>{/if}
    <span class="task-option-value">{label}</span>
    <AppIcon name="chevron-down" size={13} />
  </button>
  {#if open}
    <div bind:this={menu} {id} class="task-option-menu glass-menu" class:task-status-menu={isStatus} class:note-type-menu={kind === 'type'} role="menu" tabindex="-1" aria-label={field.name}
      use:liquidSurface={{ anchor: () => trigger }} in:liquidTransition|global out:liquidTransition|global
      onkeydown={menuKeys} onfocusout={event => {
        const next = event.relatedTarget;
        if (open && next instanceof Node && next !== trigger && !menu?.contains(next)) close(false);
      }}
      style:left={`${position.left}px`} style:top={`${position.top}px`} style:max-height={`${position.maxHeight}px`}>
      {#each choices[kind] as choice (choice.value)}
        <button type="button" class="task-option-item" role="menuitemradio" aria-checked={choice.value === value}
          tabindex="-1" onclick={() => select(choice.value)}>
          {#if isStatus}<span class="task-status-dot" data-state={choice.value} aria-hidden="true"></span>
          {:else if choice.icon}<AppIcon name={choice.icon} size={15} />{/if}
          <span class="task-option-value">{choice.label}</span>
          {#if kind === 'priority' && choice.value === 'high'}<HighPriorityIcon />{/if}
          {#if choice.value === value}<AppIcon name="check" size={14} />{/if}
        </button>
      {/each}
    </div>
  {/if}
</div>
