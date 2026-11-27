// Utilidades compartidas del arnés de rendimiento (fase 9). Sin dependencias.
import { execFileSync } from 'node:child_process';
import { lstatSync, mkdirSync, readdirSync, writeFileSync } from 'node:fs';
import { cpus, loadavg, totalmem } from 'node:os';
import { join, resolve } from 'node:path';

export const OUTPUT_DIR = resolve('output/performance');
export const PLAYWRIGHT_CLI = '@playwright/cli@0.1.22';

const quiet = (command, args) => {
  try { return execFileSync(command, args, { encoding: 'utf8', stdio: ['ignore', 'pipe', 'ignore'] }).trim(); } catch { return null; }
};

export function environment() {
  const porcelain = quiet('git', ['status', '--porcelain']);
  return {
    commit: quiet('git', ['rev-parse', 'HEAD']),
    dirty_entries: porcelain === null ? null : porcelain.split('\n').filter(Boolean).length,
    hardware: { cpu: quiet('sysctl', ['-n', 'machdep.cpu.brand_string']), cores: cpus().length, memory_bytes: totalmem() },
    macos: quiet('sw_vers', ['-productVersion']),
    versions: {
      node: process.version,
      rustc: quiet('rustc', ['-V']),
      system_webkit: quiet('plutil', ['-extract', 'CFBundleVersion', 'raw', '/System/Library/Frameworks/WebKit.framework/Resources/Info.plist']),
      playwright_cli: PLAYWRIGHT_CLI,
    },
    load_average_at_start: loadavg(),
    // Ruidosa: carga media de 1 minuto por encima de la mitad de los núcleos al empezar.
    noisy: loadavg()[0] > cpus().length / 2,
    busy_processes_at_start: busyProcesses(),
  };
}

// Procesos ajenos con más de 5% de CPU al empezar: sólo cantidad y nombre corto, para marcar ruido.
export function busyProcesses() {
  const out = quiet('ps', ['-Ao', 'pcpu=,comm=']) ?? '';
  return out.split('\n').map(line => line.trim().match(/^([\d.]+)\s+(.*)$/)).filter(Boolean)
    .map(([, cpu, command]) => ({ cpu: Number(cpu), name: command.split('/').at(-1) }))
    .filter(entry => entry.cpu > 5).sort((a, b) => b.cpu - a.cpu).slice(0, 5);
}

export function stats(values) {
  const sorted = values.filter(Number.isFinite).sort((a, b) => a - b);
  const n = sorted.length;
  if (!n) return { n: 0 };
  const rank = q => sorted[Math.min(n - 1, Math.max(0, Math.ceil(q * n) - 1))];
  const mean = sorted.reduce((sum, value) => sum + value, 0) / n;
  const stdev = Math.sqrt(sorted.reduce((sum, value) => sum + (value - mean) ** 2, 0) / n);
  const round = value => Math.round(value * 1000) / 1000;
  return { n, median: round(n % 2 ? sorted[(n - 1) / 2] : (sorted[n / 2 - 1] + sorted[n / 2]) / 2), p95: round(rank(0.95)), min: round(sorted[0]), max: round(sorted[n - 1]), mean: round(mean), stdev: round(stdev) };
}

// Bytes asignados (bloques × 512), sin seguir symlinks y contando cada inodo una vez, como `du`.
export function allocatedSize(path, seen = new Set()) {
  const total = { bytes: 0, files: 0, errors: 0 };
  const walk = current => {
    let info;
    try { info = lstatSync(current); } catch { total.errors++; return; }
    const key = `${info.dev}:${info.ino}`;
    if (seen.has(key)) return;
    seen.add(key);
    total.bytes += info.blocks * 512;
    if (info.isDirectory()) {
      let entries;
      try { entries = readdirSync(current); } catch { total.errors++; return; }
      for (const entry of entries) walk(join(current, entry));
    } else total.files++;
  };
  walk(path);
  return total;
}

export function exists(path) {
  try { lstatSync(path); return true; } catch { return false; }
}

export function writeResult(level, data) {
  mkdirSync(OUTPUT_DIR, { recursive: true });
  const env = environment();
  const stamp = new Date().toISOString().replace(/[-:]/g, '').replace(/\.\d+Z$/, 'Z');
  const file = join(OUTPUT_DIR, `${stamp}-${level}-${(env.commit ?? 'nocommit').slice(0, 7)}.json`);
  const result = { schema: 'noteka-performance/1', level, created_at: new Date().toISOString(), environment: env, ...data };
  writeFileSync(file, JSON.stringify(result, null, 2) + '\n');
  return { file, result };
}
