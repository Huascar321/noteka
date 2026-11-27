// Corpus sintético compartido por el benchmark de refresco y el arnés de rendimiento.
// Sólo datos inventados; se inserta en un workspace recién creado por el núcleo real.
export const CORPUS_SIZES = [1000, 8000];

export function seedRefreshCorpus(db, total) {
  if (!CORPUS_SIZES.includes(total)) throw new Error('Corpus inválido');
  const taskEnd = total * 0.3, noteEnd = total * 0.8, projectEnd = total * 0.85, tagEnd = total * 0.9;
  const id = i => `00000000-0000-4000-8000-${String(i).padStart(12, '0')}`;
  const entity = db.prepare("INSERT INTO entities VALUES (?,?,?,1,NULL,'2026-10-12T12:00:00.000000Z','2026-10-12T12:00:00.000000Z',?)");
  const doc = db.prepare('INSERT INTO documents VALUES (?,3,?)'), relation = db.prepare('INSERT INTO relations VALUES (?,?,?,?)');
  db.exec('BEGIN');
  try {
    for (let i = 0; i < total; i++) {
      const kind = i < taskEnd ? 'task' : i < noteEnd ? 'note' : i < projectEnd ? 'project' : i < tagEnd ? 'tag' : 'person';
      const payload = kind === 'task' ? { state: i % 4 ? 'todo' : 'done', inbox: i % 2 === 0, due_date: '2026-10-12' } : kind === 'note' ? { inbox: i % 2 === 0 } : kind === 'project' ? { state: ['planned', 'doing', 'ongoing', 'done', 'on_hold'][i % 5] } : kind === 'tag' ? { classification: ['area', 'resource', 'topic'][i % 3] } : {};
      entity.run(id(i), kind, `Synthetic ${kind} ${i}`, JSON.stringify(payload));
      if (kind === 'note') doc.run(id(i), JSON.stringify({ schema_version: 3, blocks: [{ id: 'body', type: 'paragraph', content: [{ type: 'text', text: 'synthetic content '.repeat(20) }] }] }));
    }
    let links = 0;
    for (let i = 0; i < noteEnd; i++) {
      for (const target of [projectEnd + i % (tagEnd - projectEnd), projectEnd + (i + 1) % (tagEnd - projectEnd)]) relation.run(id(total + links++), id(i), id(target), 'tag');
      if (i < taskEnd) for (const target of [noteEnd + i % (projectEnd - noteEnd), noteEnd + (i + 1) % (projectEnd - noteEnd)]) relation.run(id(total + links++), id(i), id(target), 'project');
    }
    db.exec('COMMIT');
    return { entities: total, relations: links };
  } catch (error) { db.exec('ROLLBACK'); throw error; }
}
