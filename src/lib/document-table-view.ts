import type { Node as ProseMirrorNode } from '@tiptap/pm/model';
import type { EditorView, NodeView } from '@tiptap/pm/view';
import { markdownTable } from './markdown-table';

// A lossless view over an existing Markdown code block.
export function markdownTableView(initial: ProseMirrorNode, view: EditorView, getPos: () => number | undefined): NodeView | null {
  let rows = markdownTable(initial.textContent, initial.attrs.language);
  if (!rows) return null;

  const dom = document.createElement('div');
  dom.className = 'document-table';
  if (initial.attrs.id) dom.dataset.id = initial.attrs.id;
  const contentDOM = document.createElement('code');
  const table = document.createElement('table');
  table.contentEditable = 'false';
  table.setAttribute('aria-label', 'Document table');
  const sourceDetails = document.createElement('details');
  sourceDetails.className = 'document-table-source';
  sourceDetails.contentEditable = 'false';
  const summary = document.createElement('summary');
  summary.textContent = 'Edit table as Markdown';
  const sourceInput = document.createElement('textarea');
  sourceInput.setAttribute('aria-label', 'Table Markdown');
  sourceInput.value = initial.textContent;
  sourceInput.spellcheck = false;

  function render(values: string[][]) {
    const body = document.createElement('tbody');
    for (const row of values) {
      const tr = document.createElement('tr');
      for (const cell of row) {
        const td = document.createElement('td');
        td.textContent = cell;
        tr.append(td);
      }
      body.append(tr);
    }
    table.replaceChildren(body);
  }
  render(rows);
  sourceInput.addEventListener('input', () => {
    const position = getPos();
    if (typeof position !== 'number') return;
    const current = view.state.doc.nodeAt(position);
    if (!current || !view.editable) { sourceInput.value = current?.textContent ?? ''; return; }
    view.dispatch(view.state.tr.insertText(sourceInput.value, position + 1, position + 1 + current.content.size));
  });
  sourceDetails.append(summary, sourceInput);

  // ProseMirror owns the hidden mirror for selection mapping and serialization.
  const mirror = document.createElement('pre');
  mirror.hidden = true;
  mirror.setAttribute('aria-hidden', 'true');
  mirror.append(contentDOM);
  dom.append(table, sourceDetails, mirror);
  return {
    dom, contentDOM,
    update(next: ProseMirrorNode) {
      if (next.type.name !== 'codeBlock') return false;
      const values = markdownTable(next.textContent, next.attrs.language);
      table.hidden = values === null;
      if (!values) sourceDetails.open = true;
      if (values && JSON.stringify(values) !== JSON.stringify(rows)) render(values);
      if (sourceInput.value !== next.textContent) sourceInput.value = next.textContent;
      rows = values;
      return true;
    },
    stopEvent(event) { return event.target instanceof Element && !!event.target.closest('summary,table,textarea'); },
    setSelection(anchor, head) {
      sourceDetails.open = true;
      sourceInput.focus();
      sourceInput.setSelectionRange(anchor, head);
    },
    ignoreMutation(mutation) {
      return mutation.type !== 'selection' && mutation.target !== contentDOM && !contentDOM.contains(mutation.target);
    },
  };
}
