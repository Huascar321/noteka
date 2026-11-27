<script lang="ts">
  import AppIcon from './AppIcon.svelte';
  import type { Entity } from './contracts.generated';
  import { entityIcon, entityIconColor } from './entity-appearance';
  import PropertyOptionPicker from './PropertyOptionPicker.svelte';
  import OverflowButton, { previewLimit } from './OverflowButton.svelte';
  let { payload, tags, sourceUrl = '', disabled = false, readOnly = false, captureTag = false, tagsExpanded, tagEditing = false, onchange, onopen, oneditrelations, onshowtags }: {
    payload: Record<string, unknown>;
    tags: Entity[];
    sourceUrl?: string;
    disabled?: boolean;
    readOnly?: boolean;
    captureTag?: boolean;
    tagsExpanded: boolean;
    tagEditing?: boolean;
    onchange: () => void;
    onopen: (entity: Entity) => Promise<void>;
    oneditrelations: (anchor: HTMLElement) => void;
    onshowtags: (anchor: HTMLElement) => void;
  } = $props();
  const noteType = $derived(String(payload.note_type ?? ''));
  const noteUrl = $derived(typeof payload.url === 'string' ? payload.url : sourceUrl);
  function set(key: string, value: unknown) { if (disabled || readOnly) return; payload[key] = value; onchange(); }
</script>

<fieldset class="note-page-properties" disabled={disabled}>
  <legend class="sr-only">Note properties</legend>
  <div class="note-tag-property" role="group" aria-label="Note tags">
    <span class="note-property-label"><AppIcon name="arrow-up-right" size={14} />Tag</span>
    <div class="note-tag-value" data-relation-property>
      {#if tags.length}
        <div class="note-tag-list">
          {#each tags.slice(0, previewLimit) as tag (tag.id)}<button class="note-detail-tag" title={tag.title} onclick={() => void onopen(tag)}><AppIcon name={entityIcon(tag.kind, tag.title, tag.payload)} color={entityIconColor(tag.payload)} size={15} /><span>{tag.title}{tag.archived_at ? " · archived" : ''}</span></button>{/each}
        </div>
        <div class="relation-field-actions">
          <OverflowButton total={tags.length} label="tags" expanded={tagsExpanded} onshow={onshowtags} />
          <button type="button" class="note-tag-edit icon-button" data-relation-edit aria-label="Edit note tags" title="Edit relations" aria-haspopup="dialog" aria-expanded={tagEditing} disabled={readOnly} onclick={event => oneditrelations(event.currentTarget)}><AppIcon name="chevron-down" size={13} /></button>
        </div>
      {:else}
        <button type="button" class="note-tag-empty" data-relation-edit aria-label="Edit note tags" aria-haspopup="dialog" aria-expanded={tagEditing} disabled={readOnly} onclick={event => oneditrelations(event.currentTarget)}>
          <span>{captureTag ? 'Tag selected' : 'Empty'}</span><AppIcon name="chevron-down" size={13} />
        </button>
      {/if}
    </div>
  </div>
  <label class="note-url-property">
    <span class="note-property-label"><AppIcon name="globe" size={14} />URL</span>
    <input class="glass-field note-url-input" type="url" aria-label="URL" placeholder="Empty"
      value={noteUrl} title={noteUrl || undefined} readonly={readOnly}
      oninput={(event) => set('url', event.currentTarget.value)} />
  </label>
  <label class="note-favorite-property"><span class="note-property-label"><AppIcon name="star" size={14} />Favorite</span><input aria-label="Favorite note" type="checkbox" disabled={readOnly} checked={payload.favorite === true} onchange={(event) => set('favorite', event.currentTarget.checked)} /></label>
  <PropertyOptionPicker kind="type" value={noteType} disabled={disabled || readOnly} onpick={value => set('note_type', value || null)} />
</fieldset>
