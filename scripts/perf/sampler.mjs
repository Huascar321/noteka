// Muestreo de procesos en macOS sin privilegios: CPU, memoria física, GPU y energía.
import { execFile, execFileSync } from 'node:child_process';
import { existsSync, mkdirSync, mkdtempSync, readFileSync, rmSync, statSync } from 'node:fs';
import { tmpdir } from 'node:os';
import { join, resolve } from 'node:path';
import { promisify } from 'node:util';
import { OUTPUT_DIR } from './common.mjs';

const run = promisify(execFile);
const sleep = ms => new Promise(done => setTimeout(done, ms));

// `ps -o time=`: [[dd-]hh:]mm:ss.cc → segundos.
export function parsePsTime(text) {
  const match = text.trim().match(/^(?:(\d+)-)?(?:(\d+):)?(\d+):(\d+(?:\.\d+)?)$/);
  if (!match) return null;
  const [, days = 0, hours = 0, minutes, seconds] = match;
  return Number(days) * 86400 + Number(hours) * 3600 + Number(minutes) * 60 + Number(seconds);
}

export function processTable() {
  const out = execFileSync('ps', ['-Ao', 'pid=,ppid=,time=,command='], { encoding: 'utf8', maxBuffer: 16 * 1024 * 1024 });
  return out.split('\n').map(line => line.trim().match(/^(\d+)\s+(\d+)\s+(\S+)\s+(.*)$/)).filter(Boolean)
    .map(([, pid, ppid, time, command]) => ({ pid: Number(pid), ppid: Number(ppid), cpu_seconds: parsePsTime(time), command }));
}

export function descendants(rootPid, table = processTable()) {
  const result = new Set([rootPid]);
  let grew = true;
  while (grew) {
    grew = false;
    for (const entry of table) if (result.has(entry.ppid) && !result.has(entry.pid)) { result.add(entry.pid); grew = true; }
  }
  return result;
}

// ioreg AGXDeviceUserClient: suma accumulatedGPUTime (ns) por pid creador. null si falta la clave.
export function parseGpuTimes(text) {
  const times = new Map();
  let found = false;
  for (const block of text.split(/\+-o AGXDeviceUserClient/).slice(1)) {
    const creator = block.match(/"IOUserClientCreator" = "pid (\d+),/);
    if (!creator) continue;
    const usage = [...block.matchAll(/"accumulatedGPUTime"=(\d+)/g)];
    if (usage.length) found = true;
    const pid = Number(creator[1]);
    times.set(pid, (times.get(pid) ?? 0) + usage.reduce((sum, [, value]) => sum + Number(value), 0));
  }
  return found ? times : null;
}

async function gpuTimes() {
  try { return parseGpuTimes((await run('ioreg', ['-c', 'AGXDeviceUserClient', '-r', '-d', '1'], { maxBuffer: 64 * 1024 * 1024 })).stdout); } catch { return null; }
}

// `top -l 2 -s N -stats pid,power`: la segunda muestra promedia la ventana.
export function parseTopPower(text) {
  const samples = text.split(/^PID\s+POWER\s*$/m).slice(1);
  const last = samples.at(-1) ?? '';
  return new Map([...last.matchAll(/^\s*(\d+)\s+([\d.]+)\s*$/gm)].map(([, pid, power]) => [Number(pid), Number(power)]));
}

export function parseFootprint(json) {
  return new Map((json.processes ?? []).map(entry => [entry.pid, entry.auxiliary?.phys_footprint ?? entry.footprint]));
}

export async function footprints(pids) {
  const dir = mkdtempSync(join(tmpdir(), 'noteka-perf-footprint-'));
  try {
    const file = join(dir, 'footprint.json');
    await run('footprint', ['-j', file, '-f', 'bytes', '--noCategories', ...[...pids].flatMap(pid => ['-p', String(pid)])], { maxBuffer: 16 * 1024 * 1024 });
    const json = JSON.parse(readFileSync(file, 'utf8'));
    return { per_pid: parseFootprint(json), total: json['total footprint'] ?? null };
  } catch (error) {
    return { per_pid: new Map(), total: null, error: String(error.message ?? error).slice(0, 200) };
  } finally { rmSync(dir, { recursive: true, force: true }); }
}

// Mide una ventana de `seconds` sobre el grupo que devuelve `group()` al inicio y al final.
export async function sampleWindow(group, seconds, label) {
  const startPids = group();
  const before = new Map(processTable().filter(entry => startPids.has(entry.pid)).map(entry => [entry.pid, entry]));
  const gpuBefore = await gpuTimes();
  const wallStart = performance.now();
  const top = run('top', ['-l', '2', '-s', String(seconds), '-stats', 'pid,power'], { maxBuffer: 64 * 1024 * 1024 }).then(result => result.stdout, () => '');
  await sleep(seconds * 1000);
  const topText = await top;
  const wall = (performance.now() - wallStart) / 1000;
  const endPids = new Set([...startPids, ...group()]);
  const after = processTable().filter(entry => endPids.has(entry.pid));
  const gpuAfter = await gpuTimes();
  const power = parseTopPower(topText);
  const memory = await footprints(after.map(entry => entry.pid));
  const processes = after.map(entry => {
    const start = before.get(entry.pid);
    const cpu = entry.cpu_seconds - (start?.cpu_seconds ?? 0);
    const gpu = gpuBefore && gpuAfter ? ((gpuAfter.get(entry.pid) ?? 0) - (gpuBefore.get(entry.pid) ?? 0)) / 1e9 : null;
    return {
      pid: entry.pid, name: entry.command.split(' ')[0].split('/').at(-1), started_in_window: !start,
      cpu_pct: Math.round(cpu / wall * 1000) / 10,
      gpu_pct: gpu === null ? null : Math.round(gpu / wall * 1000) / 10,
      energy_impact: power.get(entry.pid) ?? null,
      footprint_bytes: memory.per_pid.get(entry.pid) ?? null,
    };
  });
  const sum = key => processes.some(item => item[key] !== null) ? Math.round(processes.reduce((total, item) => total + (item[key] ?? 0), 0) * 10) / 10 : null;
  return {
    label, seconds: Math.round(wall * 10) / 10,
    gpu: gpuBefore && gpuAfter ? 'ioreg AGXDeviceUserClient accumulatedGPUTime' : 'no disponible',
    totals: { cpu_pct: sum('cpu_pct'), gpu_pct: gpuBefore && gpuAfter ? sum('gpu_pct') : null, energy_impact: sum('energy_impact'), footprint_bytes: memory.total },
    footprint_error: memory.error ?? null,
    processes,
  };
}

// Helper Swift para atribuir procesos XPC de WebKit a su app responsable (SPI de libSystem).
export function responsibleHelper() {
  const source = resolve('scripts/perf/responsible-pid.swift');
  const dir = join(OUTPUT_DIR, 'tools');
  const binary = join(dir, 'responsible-pid');
  mkdirSync(dir, { recursive: true });
  if (!existsSync(binary) || statSync(binary).mtimeMs < statSync(source).mtimeMs) execFileSync('swiftc', ['-O', source, '-o', binary], { stdio: 'inherit' });
  return pids => {
    if (!pids.length) return new Map();
    const out = execFileSync(binary, pids.map(String), { encoding: 'utf8' });
    return new Map([...out.matchAll(/^(\d+) (-?\d+)$/gm)].map(([, pid, responsible]) => [Number(pid), Number(responsible)]));
  };
}

export const isWebKitService = command => /com\.apple\.WebKit\.(WebContent|GPU|Networking)/.test(command);
