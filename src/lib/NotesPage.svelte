<script lang="ts">
  import { onMount, tick } from 'svelte';
  import { operate } from './api';
  import HomeNoteSection from './HomeNoteSection.svelte';
  import { HomeReader, type HomeReadState } from './home-reads';
  import { ReadQueue } from './embedded-reads';
  import type { HomePage, HomeView, EntityKind, ContextLink } from './contracts.generated';

  let { workspace, initialView, active = true, blocked = false, error = '', onopen, oncreate }: {
    workspace: string; initialView?: HomeView; active?: boolean; blocked?: boolean; error?: string;
    onopen: (id: string) => Promise<void>;
    oncreate: (kind: EntityKind, context?: ContextLink, seed?: Record<string, unknown>) => Promise<void>;
  } = $props();
  let noteState = $state<HomeReadState>();
  let root: HTMLElement;
  const queue = new ReadQueue(2);
  let notes: HomeReader | undefined;

  onMount(() => {
    notes = new HomeReader(initialView ?? 'notes_general', queue, (query, signal) => operate<HomePage>({ operation: 'home.query', input: query }, workspace, { signal }), state => noteState = state, 10, true);
    void notes.load();
    window.addEventListener('keydown', refreshKeydown, true);
    return () => { notes?.dispose(); window.removeEventListener('keydown', refreshKeydown, true); };
  });

  async function load(view?: HomeView, next = false, retry = false) {
    if (!notes) return;
    const focused = document.activeElement instanceof HTMLButtonElement ? document.activeElement : null;
    const label = focused?.textContent;
    if (retry) await notes.retry();
    else await notes.load(view, next ? notes.state.page?.next_cursor ?? undefined : undefined);
    await tick();
    if (focused && document.activeElement === document.body) {
      const section = root?.querySelector('[data-home-section="note"]');
      const replacement = [...(section?.querySelectorAll<HTMLButtonElement>('button') ?? [])].find(button => button.textContent === label && !button.disabled)
        ?? section?.querySelector<HTMLButtonElement>('.home-tabs [aria-pressed="true"]');
      if (focused.isConnected && !focused.disabled) focused.focus(); else replacement?.focus();
    }
  }
  export async function refreshPanel() { await load(); }
  function refreshKeydown(event: KeyboardEvent) {
    if (!active || event.defaultPrevented) return;
    const commandR = (event.metaKey || event.ctrlKey) && event.key.toLowerCase() === 'r';
    const f5 = event.key === 'F5' && !event.metaKey && !event.ctrlKey;
    if (event.altKey || event.shiftKey || (!commandR && !f5)) return;
    event.preventDefault();
    if (blocked || event.isComposing || event.repeat || document.querySelector('dialog[open]')) return;
    void refreshPanel();
  }
</script>

<main class="tasks-page notes-page" aria-label="Notes page" aria-keyshortcuts="Meta+R Control+R F5" bind:this={root}>
  <div class="tasks-page-content notes-page-content">
    {#if error}<p class="error" role="alert">{error}</p>{/if}
    <HomeNoteSection pageMode readState={noteState} onview={(view) => load(view)} onnext={() => load(undefined, true)} onretry={() => load(undefined, false, true)} {onopen} oncreate={(seed) => oncreate('note', undefined, seed)} onnavigate={refreshPanel} />
  </div>
</main>
