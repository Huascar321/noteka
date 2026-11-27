<script lang="ts">
  import AppIcon from './AppIcon.svelte';
  import DateField from './DateField.svelte';
  import PropertyOptionPicker from './PropertyOptionPicker.svelte';
  import ProjectField from './ProjectField.svelte';
  import type { Entity } from './contracts.generated';
  let { payload, projects, disabled = false, captureProject = false, projectsExpanded, timezone = 'UTC', onchange, onopen, oneditrelations, onshowprojects }: {
    payload: Record<string, unknown>;
    projects: Entity[];
    disabled?: boolean;
    captureProject?: boolean;
    projectsExpanded: boolean;
    timezone?: string;
    onchange: () => void;
    onopen: (entity: Entity) => Promise<void>;
    oneditrelations: (anchor: HTMLElement) => void;
    onshowprojects: (anchor: HTMLElement) => void;
  } = $props();
  const taskState = $derived(String(payload.state ?? 'todo'));
  function set(key: string, value: unknown) { payload[key] = value; onchange(); }
</script>

<fieldset class="task-page-properties" disabled={disabled}>
  <legend class="sr-only">Task properties</legend>
  <PropertyOptionPicker kind="status" value={taskState} {disabled} onpick={value => set('state', value)} />
  <div class="task-project-property" role="group" aria-label="Task project">
    <span class="task-property-label"><AppIcon name="arrow-up-right" size={14} />Project</span>
    <ProjectField {projects} name="Edit task project" emptyLabel={captureProject ? 'Project selected' : 'Empty'}
      {projectsExpanded} {onopen} {oneditrelations} {onshowprojects} />
  </div>
  <DateField label="Due" name="Due date" value={String(payload.due_date ?? '')} {timezone} {disabled} onpick={value => set('due_date', value || null)} />
  <PropertyOptionPicker kind="priority" value={String(payload.priority ?? 'normal')} {disabled} onpick={value => set('priority', value)} />
  <DateField label="Planned" name="Planned date" icon="calendar-week" value={String(payload.planned_date ?? '')} {timezone} {disabled} onpick={value => set('planned_date', value || null)} />
</fieldset>
