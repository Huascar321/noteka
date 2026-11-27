// El inventario de datos del usuario no abre archivos ni emite nombres de adjuntos o backups.
import fs, { mkdirSync, mkdtempSync, rmSync, writeFileSync } from 'node:fs';
import { syncBuiltinESMExports } from 'node:module';
import { tmpdir } from 'node:os';
import { join } from 'node:path';
import test from 'node:test';
import assert from 'node:assert/strict';

test('inventario de datos: sólo readdir/lstat y sin nombres sensibles', async () => {
  const home = mkdtempSync(join(tmpdir(), 'noteka-perf-data-test-'));
  try {
    const support = join(home, 'Library', 'Application Support', 'noteka');
    const workspace = join(support, 'workspace-secret-name');
    mkdirSync(join(workspace, 'attachments', 'ab'), { recursive: true });
    writeFileSync(join(workspace, 'noteka.sqlite'), 'x'.repeat(8192));
    writeFileSync(join(workspace, 'noteka.sqlite-wal'), 'x'.repeat(4096));
    writeFileSync(join(workspace, 'attachments', 'ab', 'medical-report-sentinel.pdf'), 'y'.repeat(20000));
    mkdirSync(join(support, 'backups', 'backup-sentinel-name'), { recursive: true });
    writeFileSync(join(support, 'backups', 'backup-sentinel-name', 'noteka.sqlite'), 'z'.repeat(4096));
    mkdirSync(join(support, 'noteka-pre-migration-0000'), { recursive: true });
    writeFileSync(join(support, 'noteka-pre-migration-0000', 'noteka.sqlite'), 'p'.repeat(4096));
    mkdirSync(join(home, 'Library', 'Caches', 'app.noteka.desktop'), { recursive: true });
    const temp = join(home, 'tmp');
    mkdirSync(join(temp, 'noteka-ocr-build-AbC123'), { recursive: true });

    // Se importa antes de instrumentar fs: el cargador de módulos lee el código fuente.
    // Los bindings ESM de node:fs son vivos, así que measure() ve las versiones instrumentadas.
    const { measure } = await import('../scripts/perf/data.mjs');
    const forbidden = ['openSync', 'readFileSync', 'createReadStream'];
    const originals = Object.fromEntries(forbidden.map(name => [name, fs[name]]));
    const opened = [];
    for (const name of forbidden) fs[name] = (path, ...rest) => { opened.push(String(path)); return originals[name](path, ...rest); };
    fs.promises.open = async path => { opened.push(String(path)); throw new Error('open prohibido'); };
    syncBuiltinESMExports();
    let result;
    try {
      result = measure({ home, temp });
    } finally {
      Object.assign(fs, originals);
      syncBuiltinESMExports();
    }
    assert.deepEqual(opened, [], 'el inventario no debe abrir archivos');
    const text = JSON.stringify(result);
    for (const sentinel of ['medical-report-sentinel', 'backup-sentinel-name', 'workspace-secret-name']) assert.ok(!text.includes(sentinel), `no expone ${sentinel}`);
    // En APFS insensible a mayúsculas "Noteka" es la misma carpeta: se cuenta una vez.
    assert.equal(result.application_support.length, 1);
    const [inventory] = result.application_support;
    assert.equal(inventory.workspaces.length, 1, 'la carpeta previa a migración no es un workspace');
    assert.equal(inventory.pre_migration.entries, 1);
    assert.ok(inventory.workspaces[0].parts.attachments >= 20000);
    assert.ok(inventory.workspaces[0].parts.sqlite_sidecars >= 4096);
    assert.equal(inventory.backups.length, 1);
    assert.equal(result.temporaries.groups['noteka-ocr-build'].entries, 1);
  } finally {
    rmSync(home, { recursive: true, force: true });
  }
});
