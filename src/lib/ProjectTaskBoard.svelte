<script lang="ts">
  import CardsBoard from './CardsBoard.svelte';
  import TaskBoardCard from './TaskBoardCard.svelte';
  import type { BoardPlacement } from './cards-board';
  import type { Entity } from './contracts.generated';
  import { moveTaskCard, TASK_BOARD_LABELS, TASK_BOARD_STATES, taskBoardOrder, taskStateOf, type TaskCardContext, type TaskState } from './task-board';

  let { tasks, workspace, label = 'Project task board', partial = false, disabled = false, createDisabled = false, createHintId, moving = $bindable(false), onopen, onchanged, oncreate, oncardcontext }: {
    tasks: Entity[];
    workspace: string;
    label?: string;
    partial?: boolean;
    disabled?: boolean;
    createDisabled?: boolean;
    createHintId?: string;
    moving?: boolean;
    onopen: (task: Entity) => Promise<void>;
    onchanged: () => Promise<void>;
    oncreate: (state: TaskState) => void;
    oncardcontext?: TaskCardContext;
  } = $props();

  const columns = TASK_BOARD_STATES.map(state => ({ state, label: TASK_BOARD_LABELS[state] }));
  const items = $derived([...tasks].sort(taskBoardOrder).map(task => ({ id: task.id, title: task.title, state: taskStateOf(task), value: task })));
  const available = $derived(!disabled && !partial && tasks.length <= 100);

  function place(placement: BoardPlacement<TaskState>, isCurrent: () => boolean) {
    return moveTaskCard(workspace, items.map(item => item.value), placement, isCurrent);
  }
</script>

{#if partial || tasks.length > 100}<p class="project-context-message">Moving cards requires all tasks in the board (up to 100).</p>{/if}
<CardsBoard {label} {columns} {items} {available} taskBoard createLabel="New task" createDisabled={disabled || createDisabled} {createHintId} bind:moving
  {oncreate} onplace={place} {onchanged}>
  {#snippet card(task, controls)}<TaskBoardCard {task} {onopen} {disabled} oncontext={oncardcontext} {...controls} />{/snippet}
</CardsBoard>
