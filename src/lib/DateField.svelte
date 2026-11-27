<script lang="ts">
  import { onDestroy, tick } from 'svelte';
  import AppIcon from './AppIcon.svelte';
  import DatePicker from './DatePicker.svelte';
  import { validCivilDate } from './project-task-calendar';

  let { label, name = label, icon = 'calendar', value, timezone, disabled = false, directEntry = false, onpick }: {
    label: string;
    name?: string;
    icon?: 'calendar' | 'calendar-week';
    value: string;
    timezone: string;
    disabled?: boolean;
    directEntry?: boolean;
    onpick: (value: string) => void;
  } = $props();

  const id = $props.id();
  const format = new Intl.DateTimeFormat('en-US', { month: 'short', day: 'numeric', year: 'numeric', timeZone: 'UTC' });
  const dateLabel = $derived(validCivilDate(value) ? format.format(new Date(`${value}T12:00:00Z`)) : value || 'Empty');
  let trigger = $state<HTMLButtonElement>();
  let open = $state(false);
  let focusOnOpen = $state(false);
  let updated = $state(false);
  let flashTimer: ReturnType<typeof setTimeout> | undefined;

  function close(restoreFocus: boolean) {
    open = false;
    if (restoreFocus) void tick().then(() => trigger?.focus());
  }

  function show(focus: boolean) {
    if (disabled || open) return;
    focusOnOpen = focus;
    open = true;
  }

  function pick(next: string) {
    onpick(next);
    if (!next) return;
    updated = true;
    if (flashTimer) clearTimeout(flashTimer);
    flashTimer = setTimeout(() => { updated = false; flashTimer = undefined; }, 460);
  }

  function keys(event: KeyboardEvent) {
    if (event.isComposing || !event.altKey || event.key !== 'ArrowDown') return;
    event.preventDefault();
    show(true);
  }

  $effect(() => { if (disabled) open = false; });
  onDestroy(() => { if (flashTimer) clearTimeout(flashTimer); });
</script>

<div class="date-field">
  <span class="date-field-label"><AppIcon name={icon} size={14} />{label}</span>
  <button type="button" bind:this={trigger} class="date-field-trigger"
    class:empty={!value} data-date={value} aria-label={name} aria-describedby={`${id}-value`} aria-haspopup="dialog" aria-expanded={open}
    aria-controls={open ? id : undefined} {disabled} class:updated onclick={event => show(event.detail === 0)} onkeydown={keys}>
    <span id={`${id}-value`} class="date-field-value">{dateLabel}</span><AppIcon name={icon} size={14} />
  </button>
</div>

{#if open && trigger}
  <DatePicker {id} label={`Choose ${name.toLowerCase()}`} anchor={trigger} {value} {timezone} {focusOnOpen} {directEntry} onpick={pick} onclose={close} />
{/if}
