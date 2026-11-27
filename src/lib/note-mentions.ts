import type { Editor } from '@tiptap/core';
import { operate } from './api';
import type { Contract } from './contracts.generated';

const pageReferencePattern = /^noteka:\/\/(note|task)\/([0-9a-f]{8}-[0-9a-f]{4}-[0-9a-f]{4}-[0-9a-f]{4}-[0-9a-f]{12})$/;
const suggestionLimit = 8;

export function pageReferenceUrl({ kind, id }: PageSuggestion) { return `noteka://${kind}/${id}`; }

export function pageReference(value: string) {
  const match = pageReferencePattern.exec(value);
  return match?.[0] === value ? { kind: match[1], id: match[2] } : null;
}

export function noteMentionQuery(editor: Editor) {
  const { empty, $from, from } = editor.state.selection;
  if (!empty || !$from.parent.isTextblock || $from.parent.type.spec.code || editor.isActive('link') || editor.isActive('code')) return null;
  const before = $from.parent.textBetween(Math.max(0, $from.parentOffset - 82), $from.parentOffset, '\n', '\ufffc');
  const match = /(?:^|[\s([{])@([^@\r\n\ufffc]{0,80})$/u.exec(before);
  if (!match) return null;
  const start = from - match[1].length - 1;
  if (editor.state.doc.rangeHasMark(start, from, editor.schema.marks.link)) return null;
  return { from: start, to: from, query: match[1] };
}

export type PageSuggestion = { id: string; title: string; kind: 'note' | 'task' };

export async function findPageSuggestions(workspace: string, query: string, sourceId?: string, signal?: AbortSignal): Promise<PageSuggestion[]> {
  const term = query.trim();
  const [notes, tasks] = await Promise.all((['note', 'task'] as const).map(async kind => {
    if (term) {
      const page = await operate<Contract['search']>(
        { operation: 'search.query', input: { query: term, kind, archived: false, limit: 24 } }, workspace, { signal },
      );
      return page.items.map(hit => ({ id: hit.entity_id, title: hit.title, kind }));
    }
    const page = await operate<Contract['entities']>(
      { operation: 'entity.list', input: { kind, archived: false, limit: suggestionLimit + 1 } }, workspace, { signal },
    );
    return page.items.map(entity => ({ id: entity.id, title: entity.title, kind }));
  }));
  const unique = new Map<string, PageSuggestion>();
  for (let index = 0; index < Math.max(notes.length, tasks.length) && unique.size < suggestionLimit; index++) {
    for (const result of [notes[index], tasks[index]]) {
      if (result && result.id !== sourceId && !unique.has(result.id)) unique.set(result.id, result);
      if (unique.size === suggestionLimit) break;
    }
  }
  return [...unique.values()];
}
