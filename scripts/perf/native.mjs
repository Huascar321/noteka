// Nivel nativo: host Tauri real (feature native-perf) sobre un workspace sintético.
// Usa la pantalla: sólo corre con NOTEKA_NATIVE_SCREEN=1 y autorización explícita del usuario.
import { execFileSync, spawn } from 'node:child_process';
import { mkdtempSync, realpathSync, rmSync } from 'node:fs';
import { DatabaseSync } from 'node:sqlite';
import { tmpdir } from 'node:os';
import { join, resolve } from 'node:path';
import { stats } from './common.mjs';
import { CORPUS_SIZES, seedRefreshCorpus } from './corpus.mjs';
import { descendants, footprints, isWebKitService, processTable, responsibleHelper, sampleWindow } from './sampler.mjs';

const sleep = ms => new Promise(done => setTimeout(done, ms));
const ROOT = resolve('.');

function cli(workspace, args, input = {}) {
  const out = execFileSync(resolve('target/debug/noteka'), ['--json', '--workspace', workspace, ...args], { input: JSON.stringify(input), encoding: 'utf8' });
  const response = JSON.parse(out);
  if (!response.ok) throw Error(`${args.join(' ')}: ${JSON.stringify(response.error)}`);
  return response.data;
}

export function syntheticWorkspace(size) {
  const root = realpathSync(mkdtempSync(join(process.env.NOTEKA_TEST_TMP || tmpdir(), 'noteka-native-perf-')));
  if (root.startsWith(ROOT + '/')) throw Error('El workspace sintético debe quedar fuera del checkout');
  const workspace = join(root, 'workspace');
  cli(workspace, ['workspace', 'create']);
  const db = new DatabaseSync(join(workspace, 'noteka.sqlite'));
  let corpus;
  try { corpus = seedRefreshCorpus(db, size); } finally { db.close(); }
  cli(workspace, ['search', 'rebuild']);
  return { root, workspace, corpus };
}

function build(mode) {
  const features = mode === 'release' ? 'native-perf,custom-protocol' : 'native-perf';
  if (mode === 'release') execFileSync('npm', ['run', 'build'], { stdio: 'inherit' });
  // Los scripts de workers crean una caché Swift nueva en el temporal en cada corrida y no la borran;
  // el arnés les da un directorio propio y lo elimina al terminar.
  const swiftCache = realpathSync(mkdtempSync(join(tmpdir(), 'noteka-perf-swift-')));
  try { execFileSync('node', ['scripts/prepare-extraction-workers.mjs', ...(mode === 'release' ? ['--release'] : [])], { stdio: 'inherit', env: { ...process.env, NOTEKA_TEST_TMP: swiftCache } }); }
  finally { rmSync(swiftCache, { recursive: true, force: true }); }
  execFileSync('cargo', ['build', '--locked', ...(mode === 'release' ? ['--release'] : []), '-p', 'noteka-desktop', '--features', features], { stdio: 'inherit' });
  return resolve('target', mode === 'release' ? 'release' : 'debug', 'noteka-desktop');
}

async function startVite() {
  const vite = spawn('npm', ['run', 'dev'], { stdio: ['ignore', 'pipe', 'inherit'], detached: false });
  for (let i = 0; i < 120; i++) {
    try { if ((await fetch('http://127.0.0.1:1420/')).ok) return vite; } catch { /* todavía no */ }
    await sleep(500);
  }
  vite.kill();
  throw Error('Vite no respondió en 127.0.0.1:1420 (¿hay otro `tauri dev` abierto?)');
}

class Host {
  constructor(binary, workspace, mode) {
    // Red denegada al host y sus sidecars; en dev se permite sólo loopback para Vite.
    // Los XPC de WebKit los lanza launchd y no heredan este sandbox.
    const profile = mode === 'dev' ? '(version 1) (allow default) (deny network*) (allow network* (remote ip "localhost:*"))' : '(version 1) (allow default) (deny network*)';
    this.spawnedAt = Date.now();
    this.child = spawn('/usr/bin/sandbox-exec', ['-p', profile, binary], { env: { ...process.env, NOTEKA_PERF_WORKSPACE: workspace }, stdio: ['pipe', 'pipe', 'inherit'] });
    this.events = [];
    this.waiters = [];
    let buffer = '';
    this.child.stdout.setEncoding('utf8');
    this.child.stdout.on('data', chunk => {
      buffer += chunk;
      for (let index; (index = buffer.indexOf('\n')) >= 0;) {
        const line = buffer.slice(0, index); buffer = buffer.slice(index + 1);
        if (!line.startsWith('NOTEKA_PERF ')) continue;
        const event = JSON.parse(line.slice('NOTEKA_PERF '.length));
        this.events.push(event);
        for (const waiter of [...this.waiters]) if (waiter.match(event)) { this.waiters.splice(this.waiters.indexOf(waiter), 1); waiter.done(event); }
      }
    });
    this.exited = new Promise(done => this.child.on('exit', code => done(code)));
  }
  wait(match, timeoutMs, label) {
    const found = this.events.find(match);
    if (found) return Promise.resolve(found);
    return new Promise((done, reject) => {
      const timer = setTimeout(() => reject(Error(`Sin respuesta nativa: ${label}`)), timeoutMs);
      this.waiters.push({ match, done: event => { clearTimeout(timer); done(event); } });
    });
  }
  async command(line, timeoutMs = 120000) {
    const before = this.events.length;
    this.child.stdin.write(line + '\n');
    const command = line.replace(/^step /, '');
    const event = await this.wait(event => this.events.indexOf(event) >= before && (event.event === 'ack' || event.event === 'error') && event.command === command, timeoutMs, line);
    if (event.event === 'error' || event.ok === false) throw Error(`${line}: ${event.message ?? 'falló'}`);
    return event;
  }
  async stop() {
    this.child.stdin.write('exit\n');
    const code = await Promise.race([this.exited, sleep(30000).then(() => null)]);
    if (code === null) { this.child.kill('SIGKILL'); await this.exited; }
  }
}

// Grupo Noteka: host y descendientes, XPC de WebKit atribuidos al host y, en dev, el árbol de Vite.
// Un binario lanzado desde una terminal (fuera de un .app) hereda el responsable de quien lo lanzó,
// y WebKit atribuye sus XPC a ese responsable. Por eso también cuentan los XPC nuevos desde el
// lanzamiento cuyo responsable es el del host.
function groupFor(host, resolveResponsible, extraRoots, servicesBefore) {
  const [hostResponsible] = resolveResponsible([host.child.pid]).values();
  return () => {
    const table = processTable();
    const pids = descendants(host.child.pid, table);
    for (const root of extraRoots) for (const pid of descendants(root, table)) pids.add(pid);
    const services = table.filter(entry => isWebKitService(entry.command));
    for (const [pid, owner] of resolveResponsible(services.map(entry => entry.pid)))
      if (pids.has(owner) || (owner === hostResponsible && !servicesBefore.has(pid))) pids.add(pid);
    return pids;
  };
}

async function measureMode(mode, workspace, options) {
  const binary = build(mode);
  const vite = mode === 'dev' ? await startVite() : null;
  const resolveResponsible = responsibleHelper();
  const startups = [], windows = [];
  let soak = null;
  const settle = Number(options['settle-seconds'] ?? 10);
  const idle = Number(options['idle-seconds'] ?? 60);
  try {
    for (let run = 1; run <= 5; run++) {
      const servicesBefore = new Set(processTable().filter(entry => isWebKitService(entry.command)).map(entry => entry.pid));
      const host = new Host(binary, workspace, mode);
      try {
        // `noteka:home-ready` espera un frame pintado: con la ventana tapada no llega. Tras 60 s se
        // trae al frente y el arranque se marca inválido.
        let startupValid = true;
        const ready = await host.wait(event => event.event === 'ready', 60000, 'ready').catch(async () => {
          startupValid = false;
          await host.command('restore');
          return host.wait(event => event.event === 'ready', 120000, 'ready tras traer al frente');
        });
        startups.push({ run, home_ready_ms: Math.round(ready.time_origin + ready.home_ready_ms - host.spawnedAt), page_home_ready_ms: Math.round(ready.home_ready_ms), cover: ready.cover, visibility: ready.visibility, focused: ready.focused, valid: startupValid && ready.visibility === 'visible' && ready.focused });
        if (run > Number(options.repetitions ?? 3)) continue;
        const group = groupFor(host, resolveResponsible, vite ? [vite.pid] : [], servicesBefore);
        // La ventana debe estar visible y con foco antes y después: tapada, WebKit pausa frames y la
        // portada. Se trae al frente y se reintenta hasta tres veces; las inválidas no entran al resumen.
        const window = async (name, seconds) => {
          for (let attempt = 1; attempt <= 3; attempt++) {
            await host.command('restore');
            await sleep(settle * 1000);
            const before = await host.command('step state');
            const sample = await sampleWindow(group, seconds, name);
            const after = await host.command('step state');
            const valid = [before, after].every(state => state.visibility === 'visible' && state.focused);
            windows.push({ run, attempt, valid, ...sample, page_state: { before: { visibility: before.visibility, focused: before.focused }, after: { visibility: after.visibility, focused: after.focused } } });
            if (valid) return;
          }
        };
        await window('home-cover-visible', idle);
        await host.command('step navigate Notes');
        await window('notes-no-cover', idle);
        await host.command('minimize');
        await sleep(settle * 1000);
        windows.push({ run, attempt: 1, valid: true, ...(await sampleWindow(group, Math.max(10, idle / 2), 'minimized')) });
        await host.command('restore');
        await host.command('step navigate Home');
        if (run === 1) {
          const seconds = Number(options['soak-seconds'] ?? 300);
          const before = await footprints(group());
          const ack = await host.command(`step soak ${seconds}`, (seconds + 120) * 1000);
          await sleep(5000);
          const after = await footprints(group());
          soak = { seconds, navigations: ack.navigations, before_bytes: before.total, after_bytes: after.total, growth_bytes: after.total - before.total };
        }
      } finally { await host.stop(); }
      await sleep(3000);
    }
  } finally { vite?.kill(); }
  const summary = name => {
    const items = windows.filter(window => window.label === name && window.valid);
    return { cpu_pct: stats(items.map(item => item.totals.cpu_pct)), gpu_pct: stats(items.map(item => item.totals.gpu_pct)), energy_impact: stats(items.map(item => item.totals.energy_impact)), footprint_bytes: stats(items.map(item => item.totals.footprint_bytes)) };
  };
  return {
    mode, binary_features: mode === 'release' ? 'native-perf,custom-protocol (release)' : 'native-perf (debug + Vite)',
    startup: { first_ms: startups[0]?.valid ? startups[0].home_ready_ms : null, warm: stats(startups.slice(1).filter(item => item.valid).map(item => item.home_ready_ms)), invalid: startups.filter(item => !item.valid).length, runs: startups },
    idle: Object.fromEntries(['home-cover-visible', 'notes-no-cover', 'minimized'].map(name => [name, summary(name)])),
    soak, invalid_windows: windows.filter(window => !window.valid).length, windows,
  };
}

export async function measure(options) {
  if (process.env.NOTEKA_NATIVE_SCREEN !== '1') throw Error('El nivel nativo abre la ventana real: requiere NOTEKA_NATIVE_SCREEN=1 y autorización explícita para usar la pantalla.');
  const size = Number(options.size ?? 8000);
  if (!CORPUS_SIZES.includes(size)) throw Error('Corpus inválido');
  const synthetic = syntheticWorkspace(size);
  const modes = String(options.modes ?? 'release,dev').split(',');
  const results = [];
  try { for (const mode of modes) results.push(await measureMode(mode, synthetic.workspace, options)); }
  // El workspace sintético no debe quedar en el temporal del sistema, salvo con --keep.
  finally { if (!options.keep) rmSync(synthetic.root, { recursive: true, force: true }); }
  return {
    scope: 'Host Tauri real con feature native-perf, workspace sintético, sandbox sin red para host/sidecars. dev = host debug + Vite, sin la copia a .app temporal ni el proceso CLI de tauri dev.',
    corpus: synthetic.corpus, synthetic_root: options.keep ? synthetic.root : null, results,
    note: 'Las compilaciones con native-perf reemplazan target/<perfil>/noteka-desktop; `npm run tauri dev` o `npm run tauri build` vuelven a compilar el binario normal.',
  };
}
