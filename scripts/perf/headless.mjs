// Nivel headless: WebKit/Chromium de Playwright con el bridge de pruebas y CLI Rust real.
// La CPU y la memoria se miden sobre los procesos del navegador de cada sesión (diferencia de conjuntos).
import { execFileSync, spawn } from 'node:child_process';
import { readFileSync, rmSync, writeFileSync } from 'node:fs';
import { join, resolve } from 'node:path';
import { startHeadlessBridge } from '../headless-bridge.mjs';
import { PLAYWRIGHT_CLI, stats } from './common.mjs';
import { CORPUS_SIZES } from './corpus.mjs';
import { descendants, footprints, processTable, sampleWindow } from './sampler.mjs';

// Procesos de navegadores automatizados: WebKit de ms-playwright y el Chrome que lanza Playwright
// (canal `chrome`, con --remote-debugging-pipe) junto con sus helpers hijos. El Chrome propio del
// usuario no usa ese flag; además sólo se cuentan los procesos nuevos de la sesión.
const browserPids = () => {
  const table = processTable();
  const pids = new Set();
  for (const root of table.filter(entry => entry.command.includes('ms-playwright') || entry.command.includes('--remote-debugging-pipe')))
    for (const pid of descendants(root.pid, table)) pids.add(pid);
  return pids;
};

function run(args) {
  return new Promise((done, reject) => {
    const child = spawn('npx', ['--yes', '--package', PLAYWRIGHT_CLI, 'playwright-cli', ...args], { stdio: 'inherit' });
    child.on('error', reject);
    child.on('exit', code => code === 0 ? done() : reject(Error(`playwright-cli ${args[1]}: ${code}`)));
  });
}

async function session(engine, size, repetition, idleSeconds, keep) {
  const before = browserPids();
  const group = () => new Set([...browserPids()].filter(pid => !before.has(pid)));
  const windows = new Map();
  const extraControl = async (step, input) => {
    if (step === 'perf_window_start') { windows.set(input.name, sampleWindow(group, input.seconds, input.name)); return true; }
    if (step === 'perf_window_end') return { process: await windows.get(input.name) };
    if (step === 'perf_footprint') { const pids = group(); const memory = await footprints(pids); return { browser_processes: pids.size, footprint_bytes: memory.total }; }
    throw Error(`Paso perf desconocido: ${step}`);
  };
  const bridge = await startHeadlessBridge(0, { extraControl });
  const name = `noteka-perf-${process.pid}-${engine}-${size}-${repetition}`;
  const config = join(bridge.root, 'playwright.json');
  // Viewport fijo y DPR 1, como la medición registrada en docs/design-system.md.
  writeFileSync(config, JSON.stringify({ browser: { launchOptions: { headless: true }, contextOptions: { serviceWorkers: 'block', viewport: { width: 1512, height: 982 }, deviceScaleFactor: 1 } } }));
  try {
    await run([`-s=${name}`, 'open', `${bridge.origin}/#size=${size}&idle=${idleSeconds}`, `--config=${config}`, ...(engine === 'webkit' ? ['--browser=webkit'] : [])]);
    await run([`-s=${name}`, 'run-code', `--filename=${resolve('tests/headless-performance.cjs')}`]);
    const [entry] = JSON.parse(readFileSync(join(bridge.root, 'results.json'), 'utf8'));
    return { repetition, transport: entry.transport, evidence: keep ? bridge.root : null, ...entry.perf };
  } finally {
    try { await run([`-s=${name}`, 'close']); } finally {
      await bridge.close();
      // El workspace sintético de cada sesión no debe quedar en el temporal del sistema.
      if (!keep) rmSync(bridge.root, { recursive: true, force: true });
    }
  }
}

// Agrega por motor y tamaño: mediana entre repeticiones de cada métrica escalar.
function aggregate(sessions) {
  const groups = {};
  for (const item of sessions) (groups[`${item.browser}-${item.size}`] ??= []).push(item);
  return Object.fromEntries(Object.entries(groups).map(([key, items]) => {
    const pick = fn => stats(items.map(fn).filter(value => value !== null && value !== undefined));
    const flows = Object.keys(items[0].flows);
    return [key, {
      repetitions: items.length,
      home_ready_ms: stats(items.flatMap(item => item.startups.map(startup => startup.home_ready_ms))),
      idle: Object.fromEntries(Object.keys(items[0].idle).map(name => [name, {
        app_frames_per_second: pick(item => item.idle[name].app_frames_per_second),
        browser_cpu_pct: pick(item => item.idle[name].process.totals.cpu_pct),
        browser_gpu_pct: pick(item => item.idle[name].process.totals.gpu_pct),
        browser_footprint_bytes: pick(item => item.idle[name].process.totals.footprint_bytes),
      }])),
      flows: Object.fromEntries(flows.map(name => [name, {
        median_ms: pick(item => item.flows[name].median), p95_ms: pick(item => item.flows[name].p95),
        late_frames: pick(item => item.flows[name].late_over_50ms ?? null),
      }])),
      memory_growth_bytes: pick(item => item.memory.after.footprint_bytes - item.memory.before.footprint_bytes),
      js_heap_growth_bytes: pick(item => item.memory.after.js_heap_bytes === null ? null : item.memory.after.js_heap_bytes - item.memory.before.js_heap_bytes),
    }];
  }));
}

function chromeVersion() {
  try { return execFileSync('plutil', ['-extract', 'CFBundleShortVersionString', 'raw', '/Applications/Google Chrome.app/Contents/Info.plist'], { encoding: 'utf8' }).trim(); } catch { return null; }
}

export async function measure(options) {
  const engines = String(options.engines ?? 'webkit,chromium').split(',');
  const sizes = String(options.sizes ?? CORPUS_SIZES.join(',')).split(',').map(Number);
  const repetitions = Number(options.repetitions ?? 3);
  const idleSeconds = Number(options['idle-seconds'] ?? 10);
  const sessions = [], failures = [];
  const keep = Boolean(options.keep);
  for (let repetition = 1; repetition <= repetitions; repetition++)
    for (const engine of engines) for (const size of sizes) {
      try { sessions.push(await session(engine, size, repetition, idleSeconds, keep)); }
      catch (error) { failures.push({ engine, size, repetition, error: String(error.message ?? error).slice(0, 500) }); }
    }
  return {
    chrome_version: chromeVersion(),
    scope: 'Playwright headless + bridge HTTP → CLI Rust por operación (sandbox sin red). No es IPC nativo ni el WKWebView del sistema; comparar sólo contra sí mismo.',
    viewport: '1512×982, DPR 1', idle_seconds: idleSeconds, engines, sizes, repetitions,
    summary: aggregate(sessions), failures, sessions,
  };
}
