import { operate } from './api';
import type { BatchApplied, BatchPlan, BatchPreview, Entity } from './contracts.generated';
import type { BoardPlacement } from './cards-board';

export type TaskState = 'todo' | 'doing' | 'done';
export type TaskCardContext = (task: Entity, anchor: HTMLButtonElement, point?: { x: number; y: number }) => void;
export const TASK_BOARD_STATES: TaskState[] = ['todo', 'doing', 'done'];
export const TASK_BOARD_LABELS: Record<TaskState, string> = { todo: 'To Do', doing: 'Doing', done: 'Done' };

export function taskStateOf(entity: Entity): TaskState | null {
  const value = (entity.payload as Record<string, unknown> | null)?.state;
  return TASK_BOARD_STATES.includes(value as TaskState) ? value as TaskState : null;
}

export function taskBoardOrder(a: Entity, b: Entity): number {
  const aFields = a.payload as Record<string, unknown>;
  const bFields = b.payload as Record<string, unknown>;
  const rank = (value: unknown) => typeof value === 'number' ? value : Number.MAX_SAFE_INTEGER;
  const date = (value: unknown) => typeof value === 'string' && value ? value : '9999-12-31';
  return rank(aFields?.board_order) - rank(bFields?.board_order)
    || date(aFields?.due_date).localeCompare(date(bFields?.due_date))
    || a.title.localeCompare(b.title) || a.id.localeCompare(b.id);
}

export async function moveTaskCard(workspace: string, tasks: Entity[], placement: BoardPlacement<TaskState>, isCurrent: () => boolean): Promise<boolean> {
  const source = tasks.find(task => task.id === placement.id);
  if (!source || !TASK_BOARD_STATES.includes(placement.state)) throw new Error('The board changed. Refresh and move the card again.');
  if (placement.beforeId === source.id) return false;
  const previous = tasks.filter(task => taskStateOf(task) === placement.state);
  const target = previous.filter(task => task.id !== source.id);
  const position = placement.beforeId === null ? target.length : target.findIndex(task => task.id === placement.beforeId);
  if (position < 0) throw new Error('The board changed. Refresh and move the card again.');
  target.splice(position, 0, source);
  if (taskStateOf(source) === placement.state && target.every((task, index) => task.id === previous[index]?.id)) return false;

  const plan: BatchPlan = { version: 1, batch_id: crypto.randomUUID(), steps: [], checks: [] };
  for (const [boardOrder, task] of target.entries()) {
    if (taskStateOf(task) === placement.state && (task.payload as Record<string, unknown>)?.board_order === boardOrder) continue;
    plan.steps.push({ key: `move_${plan.steps.length}`, operation: 'entity.update', bindings: [], input: {
      id: task.id, expected_revision: task.revision, payload: { state: placement.state, board_order: boardOrder },
    } });
  }
  if (!isCurrent() || !plan.steps.length) return false;
  const preview = await operate<BatchPreview>({ operation: 'changes.preview', input: plan }, workspace);
  if (!isCurrent()) return false;
  const applied = await operate<BatchApplied>({ operation: 'changes.apply', input: { plan, expected: preview.receipt } }, workspace);
  if (!applied.applied || applied.batch_id !== plan.batch_id) throw new Error('The move was not confirmed. Refresh the board before moving again.');
  return true;
}

/** The UI reads the fresh revision before writing; Rust still owns CAS and payload merging. */
export async function updateTaskState(workspace: string, task: Entity, state: TaskState): Promise<boolean> {
  if (!TASK_BOARD_STATES.includes(state)) throw new Error('Unsupported task status.');
  const fresh = await operate<Entity>({ operation: 'entity.get', input: { id: task.id } }, workspace);
  if (fresh.kind !== 'task' || fresh.archived_at) throw new Error('This task is no longer available.');
  const current = taskStateOf(fresh);
  if (current === state) return false;
  await operate<Entity>({
    operation: 'entity.update',
    input: { id: fresh.id, expected_revision: fresh.revision, payload: { state } },
  }, workspace);
  return true;
}
