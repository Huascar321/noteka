<script lang="ts">
  import AppIcon from './AppIcon.svelte';
  import OverflowButton, { previewLimit } from './OverflowButton.svelte';
  import { entityIcon, entityIconColor } from './entity-appearance';
  import type { Entity } from './contracts.generated';

  let { projects, name, emptyLabel = 'Empty', disabled = false, projectsExpanded, onopen, oneditrelations, onshowprojects }: {
    projects: Entity[];
    name: string;
    emptyLabel?: string;
    disabled?: boolean;
    projectsExpanded: boolean;
    onopen: (entity: Entity) => Promise<void>;
    oneditrelations: (anchor: HTMLElement) => void;
    onshowprojects: (anchor: HTMLElement) => void;
  } = $props();
</script>

<div class="task-project-value" data-relation-property>
  {#if projects.length}
    <div class="compact-relation-list">
      {#each projects.slice(0, previewLimit) as project (project.id)}<button class="task-detail-project" title={project.title} onclick={() => void onopen(project)}><AppIcon name={entityIcon(project.kind, project.title, project.payload)} color={entityIconColor(project.payload)} size={15} /><span>{project.title}</span></button>{/each}
    </div>
    <div class="relation-field-actions">
      <OverflowButton total={projects.length} label="projects" expanded={projectsExpanded} onshow={onshowprojects} />
      <button class="task-project-edit icon-button" data-relation-edit aria-label={name} title="Edit relations" aria-haspopup="dialog" {disabled} onclick={event => oneditrelations(event.currentTarget)}><AppIcon name="chevron-down" size={13} /></button>
    </div>
  {:else}
    <button type="button" class="task-project-pick" data-relation-edit aria-label={name} aria-haspopup="dialog" {disabled} onclick={event => oneditrelations(event.currentTarget)}>
      <span>{emptyLabel}</span><AppIcon name="chevron-down" size={13} />
    </button>
  {/if}
</div>
