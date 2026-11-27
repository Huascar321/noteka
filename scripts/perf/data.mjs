// Nivel de datos: inventario agregado de las carpetas de Noteka del usuario.
// Sólo readdir/lstat: no abre SQLite ni archivos, y no emite nombres de adjuntos ni de backups.
import { lstatSync, readdirSync } from 'node:fs';
import { homedir, tmpdir } from 'node:os';
import { join } from 'node:path';
import { allocatedSize, exists } from './common.mjs';
import { noteKaTemporaries } from './static.mjs';

const day = path => lstatSync(path).mtime.toISOString().slice(0, 10);
const children = path => { try { return readdirSync(path); } catch { return []; } };

function workspaceBreakdown(path) {
  const parts = { sqlite: 0, sqlite_sidecars: 0, attachments: 0, other: 0 };
  const seen = new Set();
  for (const name of children(path)) {
    const size = allocatedSize(join(path, name), seen).bytes;
    if (name === 'noteka.sqlite') parts.sqlite += size;
    else if (name.startsWith('noteka.sqlite-')) parts.sqlite_sidecars += size;
    else if (name === 'attachments') parts.attachments += size;
    else parts.other += size;
  }
  return parts;
}

// Clasifica cada carpeta de primer nivel sin exponer su nombre; las etiquetas son anónimas.
export function appSupportInventory(root) {
  const result = { workspaces: [], backups: [], pre_migration: { entries: 0, bytes: 0 }, other: { entries: 0, bytes: 0 } };
  for (const name of children(root)) {
    const path = join(root, name);
    const size = allocatedSize(path).bytes;
    if (name.startsWith('noteka-pre-migration-')) { result.pre_migration.entries++; result.pre_migration.bytes += size; }
    else if (exists(join(path, 'noteka.sqlite'))) result.workspaces.push({ label: `workspace ${result.workspaces.length + 1}`, modified: day(path), bytes: size, parts: workspaceBreakdown(path) });
    else if (name === 'backups') for (const backup of children(path)) result.backups.push({ modified: day(join(path, backup)), bytes: allocatedSize(join(path, backup)).bytes });
    else { result.other.entries++; result.other.bytes += size; }
  }
  result.total_bytes = allocatedSize(root).bytes;
  return result;
}

export function measure({ home = homedir(), temp = tmpdir() } = {}) {
  const library = join(home, 'Library');
  // APFS suele ser insensible a mayúsculas y realpath no normaliza el caso:
  // "noteka" y "Noteka" se deduplican por inodo.
  const inodes = new Set();
  const supportRoots = ['noteka', 'Noteka', 'app.noteka.desktop'].map(name => join(library, 'Application Support', name))
    .filter(exists).filter(path => { const { dev, ino } = lstatSync(path); const key = `${dev}:${ino}`; return !inodes.has(key) && inodes.add(key); });
  const sized = path => exists(path) ? { bytes: allocatedSize(path).bytes, modified: day(path) } : null;
  return {
    method: 'readdir + lstat (bloques asignados); sin abrir archivos ni emitir nombres',
    application_support: supportRoots.map(appSupportInventory),
    caches: { 'app.noteka.desktop': sized(join(library, 'Caches', 'app.noteka.desktop')) },
    webkit: Object.fromEntries(['app.noteka.desktop', 'noteka-desktop', 'dev.noteka.native-smoke', 'dev.noteka.native-perf']
      .map(name => [name, sized(join(library, 'WebKit', name))]).filter(([, value]) => value)),
    temporaries: noteKaTemporaries(temp),
  };
}
