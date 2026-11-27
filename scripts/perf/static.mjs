// Nivel estático: disco, composición del bundle frontend y binarios. No abre la app.
import { execFileSync } from 'node:child_process';
import { mkdtempSync, readdirSync, readFileSync, rmSync, statSync } from 'node:fs';
import { homedir, tmpdir } from 'node:os';
import { join, relative, resolve } from 'node:path';
import { brotliCompressSync, constants, gzipSync } from 'node:zlib';
import { allocatedSize, exists } from './common.mjs';

const SIDECARS = resolve('src-tauri/binaries');

// Agrupa los temporales de Noteka quitando sufijos aleatorios (UUID, pid/stamp, mkdtemp).
export function temporaryGroup(name) {
  return name
    .replace(/-[0-9a-f]{8}-[0-9a-f]{4}-[0-9a-f]{4}-[0-9a-f]{4}-[0-9a-f]{12}$/i, '')
    .replace(/(-\d+)+$/, '')
    .replace(/-[A-Za-z0-9]{6}$/, '');
}

export function noteKaTemporaries(dir = tmpdir()) {
  const groups = {};
  let entries = [];
  try { entries = readdirSync(dir).filter(name => name.startsWith('noteka-')); } catch { return { dir, groups, error: 'unreadable' }; }
  for (const name of entries) {
    const group = (groups[temporaryGroup(name)] ??= { bytes: 0, entries: 0, oldest: null });
    const size = allocatedSize(join(dir, name));
    const modified = statSync(join(dir, name)).mtime.toISOString().slice(0, 10);
    group.bytes += size.bytes; group.entries++;
    if (!group.oldest || modified < group.oldest) group.oldest = modified;
  }
  return { dir, groups };
}

function diskInventory() {
  const sized = path => exists(path) ? allocatedSize(path) : null;
  const target = {};
  if (exists('target')) for (const entry of readdirSync('target')) target[entry] = allocatedSize(join('target', entry));
  const debugHost = resolve('target/debug/noteka-desktop');
  const sidecars = exists(SIDECARS) ? readdirSync(SIDECARS).reduce((sum, name) => sum + statSync(join(SIDECARS, name)).size, 0) : 0;
  return {
    artifacts: { dist: sized('dist'), sidecars: sized(SIDECARS) },
    build_caches: { target, node_modules: sized('node_modules') },
    repository: { git: sized('.git'), docs: sized('docs'), openspec: sized('openspec'), public: sized('public') },
    // En `tauri dev`, dev_bundle.rs copia el host debug y los sidecars a un .app temporal en cada inicio.
    dev_relaunch_copy_bytes: exists(debugHost) ? statSync(debugHost).size + sidecars : null,
    temporaries: noteKaTemporaries(),
    dev_tools: devTools(),
  };
}

// Navegadores de Playwright fuera del repo: los usan las pruebas headless; suelen acumular versiones.
function devTools() {
  const cache = join(homedir(), 'Library', 'Caches', 'ms-playwright');
  if (!exists(cache)) return null;
  return { playwright_browsers: Object.fromEntries(readdirSync(cache).filter(name => /-\d+$/.test(name)).map(name => [name, allocatedSize(join(cache, name)).bytes])) };
}

function packageOf(id) {
  const clean = id.replace(/^\0/, '').split('?')[0];
  const marker = clean.lastIndexOf('node_modules/');
  if (marker >= 0) {
    const parts = clean.slice(marker + 'node_modules/'.length).split('/');
    return parts[0].startsWith('@') ? `${parts[0]}/${parts[1]}` : parts[0];
  }
  const local = relative(process.cwd(), clean);
  if (local.startsWith('src/')) return local.split('/').length > 2 ? `src/${local.split('/')[1]}` : 'src';
  return local.startsWith('..') || !local ? 'other' : local.split('/')[0];
}

// Build a un directorio temporal con un plugin inline que lee renderedLength por módulo.
async function bundleComposition() {
  const { build } = await import('vite');
  const outDir = mkdtempSync(join(tmpdir(), 'noteka-perf-bundle-'));
  const chunks = [];
  try {
    await build({
      logLevel: 'error',
      build: { outDir, emptyOutDir: true },
      plugins: [{
        name: 'noteka-perf-composition',
        generateBundle(_options, bundle) {
          for (const item of Object.values(bundle)) {
            if (item.type !== 'chunk') continue;
            const packages = {};
            for (const [id, module] of Object.entries(item.modules)) packages[packageOf(id)] = (packages[packageOf(id)] ?? 0) + module.renderedLength;
            chunks.push({ file: item.fileName, rendered_by_package: packages });
          }
        },
      }],
    });
    const files = [];
    const walk = dir => {
      for (const name of readdirSync(dir)) {
        const path = join(dir, name);
        if (statSync(path).isDirectory()) { walk(path); continue; }
        const bytes = readFileSync(path);
        const compressible = /\.(js|css|html|svg|json)$/.test(name);
        files.push({
          file: relative(outDir, path), bytes: bytes.length,
          gzip: compressible ? gzipSync(bytes, { level: 9 }).length : null,
          brotli: compressible ? brotliCompressSync(bytes, { params: { [constants.BROTLI_PARAM_QUALITY]: 11 } }).length : null,
        });
      }
    };
    walk(outDir);
    files.sort((a, b) => b.bytes - a.bytes);
    for (const chunk of chunks) {
      const emitted = files.find(file => file.file === chunk.file);
      const rendered = Object.values(chunk.rendered_by_package).reduce((sum, value) => sum + value, 0);
      chunk.emitted_bytes = emitted?.bytes ?? null;
      chunk.rendered_total = rendered;
      // renderedLength es previo a la minificación: se reparte el tamaño emitido en proporción.
      chunk.estimated_emitted_by_package = Object.fromEntries(Object.entries(chunk.rendered_by_package)
        .sort((a, b) => b[1] - a[1]).map(([name, value]) => [name, Math.round((emitted?.bytes ?? 0) * value / rendered)]));
      delete chunk.rendered_by_package;
    }
    const total = key => files.reduce((sum, file) => sum + (file[key] ?? 0), 0);
    return { method: 'vite build + generateBundle renderedLength (pre-minificación, reparto proporcional)', totals: { bytes: total('bytes'), gzip: total('gzip'), brotli: total('brotli') }, files, chunks };
  } finally {
    rmSync(outDir, { recursive: true, force: true });
  }
}

function machoSegments(path) {
  try {
    const out = execFileSync('size', ['-m', path], { encoding: 'utf8', stdio: ['ignore', 'pipe', 'ignore'] });
    return Object.fromEntries([...out.matchAll(/^Segment (\S+): (\d+)/gm)].map(([, name, bytes]) => [name, Number(bytes)]));
  } catch { return null; }
}

function binaries() {
  const result = [];
  for (const profile of ['debug', 'release']) {
    for (const name of ['noteka-desktop', 'noteka', 'noteka-mcp']) {
      const path = resolve('target', profile, name);
      if (exists(path)) result.push({ profile, name, bytes: statSync(path).size, segments: machoSegments(path) });
    }
  }
  if (exists(SIDECARS)) for (const name of readdirSync(SIDECARS)) {
    const path = join(SIDECARS, name);
    result.push({ profile: 'sidecar', name, bytes: statSync(path).size, segments: machoSegments(path) });
  }
  return result;
}

export async function measure() {
  return { disk: diskInventory(), bundle: await bundleComposition(), binaries: binaries() };
}
