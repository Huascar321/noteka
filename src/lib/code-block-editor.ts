import CodeBlock from '@tiptap/extension-code-block';
import { closeHistory } from '@tiptap/pm/history';
import type { Node as ProseMirrorNode } from '@tiptap/pm/model';
import { Plugin, PluginKey } from '@tiptap/pm/state';
import { Decoration, DecorationSet, type EditorView } from '@tiptap/pm/view';
import type { SyntaxResult } from './code-syntax';
import { markdownTableView } from './document-table-view';

const languages = new Map<string, string>([
  ['plaintext', 'Plain Text'], ['bash', 'Bash'], ['c', 'C'], ['cpp', 'C++'], ['csharp', 'C#'],
  ['css', 'CSS'], ['diff', 'Diff'], ['go', 'Go'], ['graphql', 'GraphQL'],
  ['xml', 'HTML / XML'], ['ini', 'INI'], ['java', 'Java'], ['javascript', 'JavaScript'],
  ['json', 'JSON'], ['kotlin', 'Kotlin'], ['lua', 'Lua'], ['makefile', 'Makefile'],
  ['markdown', 'Markdown'], ['objectivec', 'Objective-C'], ['perl', 'Perl'], ['php', 'PHP'],
  ['python', 'Python'], ['r', 'R'], ['ruby', 'Ruby'], ['rust', 'Rust'], ['scss', 'SCSS'],
  ['sql', 'SQL'], ['swift', 'Swift'], ['typescript', 'TypeScript'], ['vbnet', 'Visual Basic'],
  ['yaml', 'YAML'],
]);

const aliases = new Map([
  ['text', 'plaintext'], ['plain text', 'plaintext'], ['plain', 'plaintext'], ['txt', 'plaintext'],
  ['html', 'xml'], ['js', 'javascript'], ['jsx', 'javascript'], ['ts', 'typescript'], ['tsx', 'typescript'],
  ['py', 'python'], ['sh', 'bash'], ['zsh', 'bash'], ['c++', 'cpp'], ['c#', 'csharp'],
  ['plsql', 'sql'], ['pl/sql', 'sql'], ['postgresql', 'sql'], ['mysql', 'sql'], ['yml', 'yaml'],
]);

function languageKey(value: unknown): string | null {
  if (typeof value !== 'string') return null;
  const key = value.trim().toLowerCase();
  return aliases.get(key) ?? (key && key !== 'auto' ? key : null);
}

export const codeSettings = new PluginKey<CodePresentation>('notekaCode');
type CodePresentation = { auto: boolean; needsSyntax: boolean; decorations: DecorationSet };
let syntax: typeof import('./code-syntax') | undefined;
let syntaxLoad: Promise<typeof import('./code-syntax')> | undefined;

export const CodeBlockEditor = CodeBlock.extend({
  addNodeView() {
    return ({ node, editor, view, getPos, decorations }) => {
      const table = markdownTableView(node, view, getPos);
      if (table) return table;
      const dom = document.createElement('div');
      dom.className = 'code-block';
      const toolbar = document.createElement('div');
      toolbar.className = 'code-block-toolbar';
      toolbar.contentEditable = 'false';
      const language = document.createElement('select');
      language.className = 'code-language';
      language.setAttribute('aria-label', 'Code language');
      const automatic = new Option('Auto', '');
      language.add(automatic);
      for (const [value, label] of languages) language.add(new Option(label, value));
      const unknown = new Option();
      unknown.disabled = true;
      const pre = document.createElement('pre');
      const contentDOM = document.createElement('code');
      pre.append(contentDOM);
      toolbar.append(language);
      dom.append(toolbar, pre);

      function update(current: ProseMirrorNode, applied: readonly Decoration[]) {
        if (current.type !== node.type) return false;
        if (current.attrs.id) dom.dataset.id = current.attrs.id;
        else delete dom.dataset.id;
        const key = languageKey(current.attrs.language);
        const meta = applied.find(decoration => decoration.spec.code)?.spec;
        if (key && !languages.has(key)) {
          unknown.value = key;
          unknown.text = current.attrs.language;
          if (!unknown.parentElement) language.add(unknown);
        } else unknown.remove();
        const detected = meta?.detected ? languages.get(meta.detected) ?? meta.detected : undefined;
        automatic.text = detected ? `Auto · ${detected}` : 'Auto';
        language.value = key ?? '';
        language.disabled = !editor.isEditable;
        return true;
      }

      language.addEventListener('change', () => {
        if (!editor.isEditable) return;
        const pos = getPos();
        if (typeof pos !== 'number') return;
        const current = editor.state.doc.nodeAt(pos);
        if (current?.type !== node.type) return;
        editor.view.dispatch(closeHistory(editor.state.tr).setNodeMarkup(pos, undefined, {
          ...current.attrs, language: language.value || null,
        }));
      });
      update(node, decorations);
      return {
        dom, contentDOM, update,
        stopEvent: event => event.target instanceof Node && toolbar.contains(event.target),
        ignoreMutation: mutation => toolbar.contains(mutation.target) || mutation.type === 'attributes' && mutation.target === dom,
      };
    };
  },

  addProseMirrorPlugins() {
    const editor = this.editor;
    const cache = new WeakMap<ProseMirrorNode, { auto: boolean; result: SyntaxResult }>();
    function present(doc: ProseMirrorNode, auto: boolean): CodePresentation {
      let needsSyntax = false;
      const decorations: Decoration[] = [];
      doc.descendants((node, pos) => {
        if (node.type.name !== 'codeBlock') return;
        const language = languageKey(node.attrs.language);
        let detected: string | undefined;
        if (node.content.size && (language ? language !== 'plaintext' : auto)) {
          if (syntax) {
            const previous = cache.get(node);
            const result = previous?.auto === auto ? previous.result : syntax.codeSyntax(node.textContent, language, auto);
            cache.set(node, { auto, result });
            detected = result.detected;
            for (const token of result.tokens) {
              decorations.push(Decoration.inline(pos + 1 + token.from, pos + 1 + token.to, { class: token.classes }));
            }
          } else needsSyntax = true;
        }
        decorations.push(Decoration.node(pos, pos + node.nodeSize, {}, { code: true, detected, editable: editor.isEditable }));
        return false;
      });
      return { auto, needsSyntax, decorations: DecorationSet.create(doc, decorations) };
    }

    return [
      ...(this.parent?.() ?? []),
      new Plugin({
        key: codeSettings,
        state: {
          init: (_, state) => present(state.doc, false),
          apply(transaction, previous) {
            const auto = transaction.getMeta(codeSettings) as boolean | undefined;
            return transaction.docChanged || auto !== undefined ? present(transaction.doc, auto ?? previous.auto) : previous;
          },
        },
        props: { decorations: state => codeSettings.getState(state)?.decorations },
        view(view) {
          let disposed = false;
          let requested = false;
          function load(current: EditorView) {
            const state = codeSettings.getState(current.state);
            if (!state?.needsSyntax || requested) return;
            requested = true;
            syntaxLoad ??= import('./code-syntax').then(module => syntax = module);
            void syntaxLoad.then(() => {
              if (disposed) return;
              const active = codeSettings.getState(current.state);
              if (active) current.dispatch(current.state.tr.setMeta(codeSettings, active.auto));
            }).catch(error => console.warn('[Noteka] Could not load code highlighting.', error));
          }
          load(view);
          return { update: load, destroy() { disposed = true; } };
        },
      }),
    ];
  },
});
