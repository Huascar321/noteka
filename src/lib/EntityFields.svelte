<script lang="ts">
  import { noteTypes } from './note-types';
  import type { EntityKind } from './contracts.generated';
  import GoalPicker from './GoalPicker.svelte';
  import PersonTextValues from './PersonTextValues.svelte';
  import DateField from './DateField.svelte';
  let { kind, payload, timezone, workspace = '', disabled = false, noteSecondaryOnly = false, projectSecondaryOnly = false, tagSecondaryOnly = false, goalSecondaryOnly = false, onchange }: { kind: EntityKind; payload: Record<string, unknown>; timezone: string; workspace?: string; disabled?: boolean; noteSecondaryOnly?: boolean; projectSecondaryOnly?: boolean; tagSecondaryOnly?: boolean; goalSecondaryOnly?: boolean; onchange: () => void } = $props();
  const visual = ['icon', 'icon_color'];
  const contactFields = [{key:'job_title',label:'Title'}, {key:'location',label:'Location'}, {key:'phone',label:'Phone'}, {key:'email',label:'Email'}, {key:'instagram',label:'Instagram'}, {key:'linkedin',label:'LinkedIn'}, {key:'twitter',label:'Twitter/X'}, {key:'website',label:'Website'}] as const;
  const allowed: Record<EntityKind, string[]> = { note: ['inbox', 'note_type', 'favorite', 'source', 'goal', 'milestone', ...visual], task: ['state', 'priority', 'inbox', 'planned_date', 'due_date', 'parent_task_id', 'subtasks_enabled', 'board_order', ...visual], project: ['state', 'purpose', 'start_date', 'end_date', 'source', 'board_order', ...visual], tag: ['classification', 'favorite', 'source', 'source_activity_at', ...visual], person: ['relationships', 'company', 'photo', 'photo_position', 'birthday', 'check_in', 'last_check_in', 'pipeline_status', 'source', 'gallery_order', 'interests', ...contactFields.map(field => field.key), ...visual] };
  const unrepresented = $derived(Object.keys(payload).filter(k => !allowed[kind].includes(k)));
  function set(key: string, value: unknown) { payload[key] = value; onchange(); }
  const goal = $derived(kind === 'note' && payload.goal && typeof payload.goal === 'object' && !Array.isArray(payload.goal) ? payload.goal as Record<string, unknown> : null);
  const milestone = $derived(kind === 'note' && payload.milestone && typeof payload.milestone === 'object' && !Array.isArray(payload.milestone) ? payload.milestone as Record<string, unknown> : null);
  function setNested(type: 'goal' | 'milestone', key: string, value: unknown) { set(type, { ...payload[type] as Record<string, unknown>, [key]: value }); }
</script>

{#if kind !== 'task' || unrepresented.length}
<fieldset class="entity-fields" disabled={disabled}>
  <legend class="sr-only">Properties</legend>
  {#if goal}
    {#if !goalSecondaryOnly}<label>Status<select aria-label="Goal status" value={String(goal.state ?? 'dream')} onchange={(event) => setNested('goal', 'state', event.currentTarget.value)}><option value="active">Active</option><option value="dream">Dream</option><option value="achieved">Achieved</option></select></label>{/if}
    <DateField label="Goal Set" value={String(goal.goal_set ?? '')} {timezone} {disabled} directEntry onpick={value => setNested('goal', 'goal_set', value || null)} />
    <DateField label="Target Deadline" name="Goal Target Deadline" value={String(goal.target_deadline ?? '')} {timezone} {disabled} directEntry onpick={value => setNested('goal', 'target_deadline', value || null)} />
    <DateField label="Achieved" name="Date achieved" value={String(goal.achieved_on ?? '')} {timezone} {disabled} directEntry onpick={value => setNested('goal', 'achieved_on', value || null)} />
  {:else if milestone}
    {#if workspace}<GoalPicker {workspace} value={typeof milestone.goal_id === 'string' ? milestone.goal_id : null} {disabled} onchange={(id) => setNested('milestone', 'goal_id', id)} />{/if}
    <DateField label="Target Deadline" name="Milestone Target Deadline" value={String(milestone.target_deadline ?? '')} {timezone} {disabled} directEntry onpick={value => setNested('milestone', 'target_deadline', value || null)} />
    <DateField label="Date Completed" value={String(milestone.completed_on ?? '')} {timezone} {disabled} directEntry onpick={value => setNested('milestone', 'completed_on', value || null)} />
  {:else if kind === 'note' && !noteSecondaryOnly}
    <label>Type<select aria-label="Note type" value={String(payload.note_type ?? '')} onchange={(e) => set('note_type', e.currentTarget.value || null)}><option value="">No type</option>{#each noteTypes as [value,label]}<option {value}>{label}</option>{/each}</select></label>
    <label class="checkbox-label"><input aria-label="Favorite note" type="checkbox" checked={payload.favorite === true} onchange={(e) => set('favorite', e.currentTarget.checked)} /> Favorite</label>
  {/if}
  {#if kind === 'project'}
    {#if !projectSecondaryOnly}<label>Status<select aria-label="Project status" value={String(payload.state ?? 'planned')} onchange={(e) => set('state', e.currentTarget.value)}><option value="planned">Planned</option><option value="doing">In progress</option><option value="ongoing">Ongoing</option><option value="on_hold">On hold</option><option value="done">Completed</option></select></label>{/if}
    <label>Outcome or purpose<textarea aria-label="Purpose" value={String(payload.purpose ?? '')} onchange={(e) => set('purpose', e.currentTarget.value)}></textarea></label>
    <DateField label="Start" name="Project start" value={String(payload.start_date ?? '')} {timezone} {disabled} directEntry onpick={value => set('start_date', value || null)} />
    {#if !projectSecondaryOnly}<DateField label="End" name="Project end" value={String(payload.end_date ?? '')} {timezone} {disabled} directEntry onpick={value => set('end_date', value || null)} />{/if}
  {:else if kind === 'tag' && !tagSecondaryOnly}
    <label>Classification<select aria-label="Classification" value={String(payload.classification ?? 'topic')} onchange={(e) => set('classification', e.currentTarget.value)}><option value="area">Area</option><option value="resource">Resource</option><option value="entity">Entity</option><option value="topic">Topic</option></select></label>
  {:else if kind === 'person'}
    <label>Company<input aria-label="Company" maxlength="512" value={String(payload.company ?? '')} onchange={(e) => set('company', e.currentTarget.value || null)} /></label>
    {#each contactFields as field (field.key)}<label>{field.label}<input aria-label={field.label} maxlength="2048" value={String(payload[field.key] ?? '')} onchange={(e) => set(field.key, e.currentTarget.value || null)} /></label>{/each}
    <PersonTextValues kind="interests" value={payload.interests} {disabled} onchange={values => set('interests', values)} />
    <PersonTextValues kind="relationships" value={payload.relationships} {disabled} onchange={values => set('relationships', values)} />
    <DateField label="Birthday" value={String(payload.birthday ?? '')} {timezone} {disabled} directEntry onpick={value => set('birthday', value || null)} />
    <DateField label="Next check-in" value={String(payload.check_in ?? '')} {timezone} {disabled} directEntry onpick={value => set('check_in', value || null)} />
    <DateField label="Last check-in" value={String(payload.last_check_in ?? '')} {timezone} {disabled} directEntry onpick={value => set('last_check_in', value || null)} />
    <label>Pipeline<select aria-label="Person pipeline" value={String(payload.pipeline_status ?? '')} onchange={(e) => set('pipeline_status', e.currentTarget.value || null)}><option value="">No status</option>{#each [['prospect','Prospect'],['contacted','Contacted'],['negotiating','Negotiating'],['rejected','Rejected'],['closed','Closed']] as [value,label]}<option {value}>{label}</option>{/each}</select></label>
  {/if}
  {#if kind === 'tag'}{#if !tagSecondaryOnly}<label class="checkbox-label"><input aria-label="Favorite tag" type="checkbox" checked={payload.favorite === true} onchange={(e) => set('favorite', e.currentTarget.checked)} /> Favorite</label>{/if}{#if payload.source_activity_at}<p class="metadata">Source activity: {String(payload.source_activity_at)}</p>{/if}{/if}
  {#if (kind === 'note' || kind === 'project' || kind === 'tag' || kind === 'person') && payload.source && typeof payload.source === 'object'}<details class="note-source"><summary>Imported source</summary><pre>{JSON.stringify(payload.source, null, 2)}</pre></details>{/if}
  {#if unrepresented.length}<p class="conflict">Unrepresented fields preserved: {unrepresented.join(', ')}. These are not converted or removed; you can only change the title without replacing this payload.</p>{/if}
</fieldset>
{/if}
