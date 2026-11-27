import { common, createLowlight } from 'lowlight';

const engine = createLowlight(common);
type RootContent = ReturnType<typeof engine.highlight>['children'][number];
const detectable = ['json', 'javascript', 'typescript', 'python', 'xml', 'css', 'bash', 'java', 'rust', 'csharp', 'cpp', 'go', 'ruby', 'php', 'swift', 'kotlin', 'yaml'];
const sqlStatement = /^\s*(?:SELECT\b[\s\S]+?(?:\bFROM\b|;)|WITH\s+\w+\s+AS\s*\(|INSERT\s+INTO\b|UPDATE\s+[\w.]+\s+SET\b|DELETE\s+FROM\b|(?:CREATE|ALTER|DROP)\s+(?:TABLE|VIEW|INDEX|SCHEMA|FUNCTION|PROCEDURE)\b)/im;
const codeShape = /[{}()[\]=;]|^\s*<\/?[a-z][\w-]*(?:\s|>)|^\s*#!|\n {2,}\S|^[\w.-]+:\s[^\n]+\n[\w.-]+:\s/m;
const maxHighlightLength = 32_000;
const maxSampleLength = 6_000;
export type SyntaxToken = { from: number; to: number; classes: string };
export type SyntaxResult = { tokens: SyntaxToken[]; detected?: string };

export function codeSyntax(text: string, language: string | null, auto: boolean): SyntaxResult {
  if (!text || text.length > maxHighlightLength || language === 'plaintext') return { tokens: [] };

  let detected: string | undefined;
  if (!language && auto) {
    const sample = text.slice(0, maxSampleLength);
    if (sqlStatement.test(sample)) detected = 'sql';
    else if (sample.trim().length >= 12 && codeShape.test(sample)) {
      const guess = engine.highlightAuto(sample, { subset: detectable }).data;
      if (guess?.language && (guess.relevance ?? 0) >= 2) detected = guess.language;
    }
  }

  const grammar = language ?? detected;
  if (!grammar || !engine.registered(grammar)) return { tokens: [] };

  const tokens: SyntaxToken[] = [];
  let offset = 0;
  function visit(nodes: RootContent[], inherited: string[]) {
    for (const node of nodes) {
      if (node.type === 'text') {
        const end = offset + node.value.length;
        if (offset < end && inherited.length) tokens.push({ from: offset, to: end, classes: inherited.join(' ') });
        offset = end;
      } else if (node.type === 'element') {
        const classes = node.properties.className;
        visit(node.children, Array.isArray(classes) ? [...inherited, ...classes.map(String)] : inherited);
      }
    }
  }
  visit(engine.highlight(grammar, text).children, []);
  return { tokens, detected };
}
