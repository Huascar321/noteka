<script lang="ts">
  import { liquidSurface, liquidTransition } from './liquid-overlay';
  import { onDestroy } from 'svelte';
  import AppIcon from './AppIcon.svelte';
  import { ICON_COLORS, ICON_OPTIONS, iconColor } from './icon-set';
  import { importIconImage, visualIconName } from './visual-icon';
  import { relationPopupPosition } from './relation-popup-position';
  let {
    icon,
    color = null,
    size = 38,
    label,
    workspace,
    customized = false,
    disabled = false,
    onchange,
    onbusy,
  }: {
    icon?: string | null;
    color?: string | null;
    size?: number;
    label?: string;
    workspace: string;
    customized?: boolean;
    disabled?: boolean;
    onchange: (value: { icon: string | null; color: string | null }) => void;
    onbusy: (busy: boolean) => void;
  } = $props();
  let open = $state(false);
  let root: HTMLDivElement;
  let fileInput = $state<HTMLInputElement>();
  let importing = $state(false);
  let uploadError = $state('');
  let panelPosition = $state({ left: 0, width: 292 });
  let mounted = true;
  const current = $derived(visualIconName(icon));
  const currentColor = $derived(iconColor(color) ?? null);
  function choose(name: string) {
    if (disabled) return;
    onchange({ icon: name, color: currentColor });
  }
  function paint(value: string | null) {
    if (disabled) return;
    onchange({ icon: current, color: value });
  }
  function removeIcon() {
    if (disabled || importing) return;
    onchange({ icon: null, color: null });
    uploadError = ''; open = false;
    root.querySelector<HTMLButtonElement>('.icon-trigger')?.focus({ preventScroll: true });
  }
  function positionPanel() {
    const trigger = root?.querySelector<HTMLButtonElement>('.icon-trigger');
    if (!trigger) return;
    const boundary = root.closest('.workspace-tab-panel')?.getBoundingClientRect();
    const position = relationPopupPosition(trigger, 0, Infinity, boundary);
    if (position) panelPosition = { left: position.left - root.getBoundingClientRect().left, width: Math.min(292, position.width) };
  }
  async function upload(event: Event & { currentTarget: HTMLInputElement }) {
    const file = event.currentTarget.files?.[0];
    event.currentTarget.value = '';
    if (!file || disabled || importing) return;
    importing = true; uploadError = ''; onbusy(true);
    try {
      const name = await importIconImage(workspace, file);
      if (mounted) onchange({ icon: name, color: null });
    } catch (error) {
      if (mounted) uploadError = error instanceof Error ? error.message : 'Could not import the image.';
    } finally {
      if (mounted) { importing = false; onbusy(false); }
    }
  }
  onDestroy(() => { mounted = false; if (importing) onbusy(false); });
  $effect(() => { if (disabled) open = false; });
</script>

<svelte:window onresize={() => { if (open) positionPanel(); }} onkeydown={(event) => { if (event.key === 'Escape' && open) { event.preventDefault(); open = false; } }} onclick={(event) => { if (open && root && event.target instanceof Node && !root.contains(event.target)) open = false; }} />

<div class="icon-picker" bind:this={root}>
  <button
    type="button"
    class="icon-trigger" class:with-label={!!label}
    aria-label={label ?? 'Choose icon and color'}
    aria-expanded={open}
    {disabled}
    onclick={() => { if (!open) positionPanel(); open = !open; }}
    style:width={label ? undefined : `${size + 14}px`} style:height={`${size + 14}px`}
  ><AppIcon name={current} color={currentColor ?? undefined} {size} />{#if label}<span>{label}</span>{/if}</button>
  {#if open}
    <div class="icon-panel glass-menu" use:liquidSurface={{ anchor: () => root?.querySelector('.icon-trigger') }} in:liquidTransition|global out:liquidTransition|global role="dialog" aria-label="Page icon"
      style:left={`${panelPosition.left}px`} style:width={`${panelPosition.width}px`}>
      <p class="icon-caption">Icon</p>
      <input type="file" hidden bind:this={fileInput} accept="image/png,image/svg+xml,.png,.svg" onchange={upload} />
      <button type="button" class="icon-upload glass-secondary" disabled={importing} onclick={() => fileInput?.click()}>
        <AppIcon name="camera" size={15} />{importing ? 'Importing…' : 'Upload image'}<small>PNG, SVG</small>
      </button>
      {#if uploadError}<p class="icon-upload-error" role="alert">{uploadError}</p>{/if}
      <div class="icon-grid">
        {#each ICON_OPTIONS as option}
          <button
            type="button"
            class:selected={current === option.name}
            aria-label={option.label}
            aria-pressed={current === option.name}
            title={option.label}
            disabled={importing}
            onclick={() => choose(option.name)}
          ><AppIcon name={option.name} size={18} /></button>
        {/each}
      </div>
      <p class="icon-caption">Color</p>
      <div class="color-grid">
        {#each ICON_COLORS as option}
          <button
            type="button"
            class:selected={currentColor === option.value}
            class:default-color={option.value === null}
            aria-label={option.label}
            aria-pressed={currentColor === option.value}
            title={option.label}
            disabled={importing}
            style:background={option.value ?? 'transparent'}
            onclick={() => paint(option.value)}
          ></button>
        {/each}
      </div>
      <div class="icon-actions">
        {#if customized}<button type="button" class="icon-remove" disabled={importing} onclick={removeIcon}>Remove icon</button>{/if}
        <button type="button" disabled={importing} onclick={() => { paint(null); open = false; }}>Reset color</button>
        <button type="button" class="primary" onclick={() => open = false}>Done</button>
      </div>
    </div>
  {/if}
</div>

<style>
  .icon-picker { position: relative; flex: 0 0 auto; }
  .icon-trigger { display: grid; place-items: center; width: 58px; height: 58px; padding: 0; border: 1px solid transparent; border-radius: 10px; background: transparent; color: var(--text); }
  .icon-trigger:hover { background: var(--hover); border-color: var(--border); }
  .icon-trigger:disabled { opacity:1; cursor:default; background:transparent; border-color:transparent; }
  .icon-trigger.with-label { display:inline-flex; width:auto; gap:7px; padding:0 6px; font-size:12px; color:var(--muted); }
  .icon-panel { position: absolute; z-index: 30; top: calc(100% + 6px); left: 0; width: 292px; padding: 12px; background: var(--surface); border: 1px solid var(--border); border-radius: 9px; box-shadow: 0 14px 35px #0005; }
  .icon-caption { margin: 0 0 8px; color: var(--muted); font-size: 10px; letter-spacing: .08em; text-transform: uppercase; }
  .icon-grid { display: grid; grid-template-columns: repeat(8, minmax(0, 1fr)); gap: 3px; margin-bottom: 15px; }
  .icon-grid button { display: grid; place-items: center; width: 100%; max-width: 31px; height: 31px; padding: 0; border: 1px solid transparent; background: transparent; color: var(--text); }
  .icon-grid button:hover, .icon-grid button.selected { background: var(--selected); border-color: var(--border); }
  .color-grid { display: flex; gap: 7px; flex-wrap: wrap; margin-bottom: 14px; }
  .color-grid button { position: relative; width: 25px; height: 25px; padding: 0; border: 2px solid var(--border); border-radius: 50%; }
  .color-grid button.selected::before { content:''; position:absolute; z-index:1; inset:50% auto auto 50%; transform:translate(-50%,-50%); width:8px; height:8px; border-radius:50%; background:#fff; border:1px solid #222; }
  .color-grid button.default-color::after { content: ""; position: absolute; inset: 4px; border-top: 2px solid var(--error); transform: rotate(-45deg); }
  .icon-actions { display:flex; flex-wrap:wrap; align-items:center; gap:8px; }
  .icon-actions button { font-size: 11px; padding: 6px 8px; }
  .icon-actions .icon-remove { color:var(--error); }
  .icon-actions .primary { margin-left:auto; }
  .icon-upload { display:flex; width:100%; align-items:center; gap:6px; margin-bottom:8px; padding:5px 8px; font-size:12px; }
  .icon-upload small { margin-left:auto; color:var(--muted); font-size:10px; }
  .icon-upload-error { margin:0 0 8px; color:var(--error); font-size:12px; }
</style>
