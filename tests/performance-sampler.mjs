// Parsers del muestreador y atribución de procesos XPC de WebKit (scripts/perf/sampler.mjs).
import test from 'node:test';
import assert from 'node:assert/strict';
import { existsSync } from 'node:fs';
import { isWebKitService, parseFootprint, parseGpuTimes, parsePsTime, parseTopPower, processTable, responsibleHelper, sampleWindow } from '../scripts/perf/sampler.mjs';

test('ps time a segundos', () => {
  assert.equal(parsePsTime('0:01.25'), 1.25);
  assert.equal(parsePsTime('12:03.50'), 723.5);
  assert.equal(parsePsTime('1:02:03.00'), 3723);
  assert.equal(parsePsTime('2-01:00:00.00'), 176400);
  assert.equal(parsePsTime('basura'), null);
});

test('GPU: suma por pid creador y null cuando falta la clave', () => {
  const sample = `+-o AGXDeviceUserClient  <class AGXDeviceUserClient>
    {
      "IOUserClientCreator" = "pid 10, Synthetic"
      "AppUsage" = ({"API"="Metal","accumulatedGPUTime"=1500},{"API"="Metal","accumulatedGPUTime"=500})
    }
+-o AGXDeviceUserClient  <class AGXDeviceUserClient>
    {
      "IOUserClientCreator" = "pid 10, Synthetic"
      "AppUsage" = ({"API"="Metal","accumulatedGPUTime"=1000})
    }`;
  assert.deepEqual([...parseGpuTimes(sample)], [[10, 3000]]);
  const withoutKey = `+-o AGXDeviceUserClient  <class AGXDeviceUserClient>
    {
      "IOUserClientCreator" = "pid 10, Synthetic"
    }`;
  assert.equal(parseGpuTimes(withoutKey), null, 'sin accumulatedGPUTime la métrica es no disponible');
  assert.equal(parseGpuTimes(''), null);
});

test('top: usa la segunda muestra', () => {
  const sample = 'Processes: 1\nPID    POWER\n10     0.0  \n11     0.0\n\nProcesses: 1\nPID    POWER\n10     12.5 \n11     0.3\n';
  assert.deepEqual([...parseTopPower(sample)], [[10, 12.5], [11, 0.3]]);
});

test('footprint: phys_footprint por pid', () => {
  const map = parseFootprint({ processes: [{ pid: 1, footprint: 10, auxiliary: { phys_footprint: 12 } }, { pid: 2, footprint: 7 }] });
  assert.deepEqual([...map], [[1, 12], [2, 7]]);
});

test('ventana de muestreo sobre el propio proceso', async () => {
  const window = await sampleWindow(() => new Set([process.pid]), 1, 'self');
  const self = window.processes.find(entry => entry.pid === process.pid);
  assert.ok(self && self.footprint_bytes > 0, 'memoria física del proceso');
  assert.ok(self.cpu_pct >= 0);
  assert.ok(window.gpu === 'no disponible' || window.totals.gpu_pct !== null);
});

test('atribución: los XPC de WebKit pertenecen a una app empaquetada', { skip: process.platform !== 'darwin' }, () => {
  const resolve = responsibleHelper();
  const table = processTable();
  const services = table.filter(entry => isWebKitService(entry.command));
  if (!services.length) return;
  const responsible = resolve(services.map(entry => entry.pid));
  assert.equal(responsible.size, services.length);
  const byPid = new Map(table.map(entry => [entry.pid, entry.command]));
  for (const [pid, owner] of responsible) {
    assert.notEqual(owner, pid, 'un XPC de WebKit no es responsable de sí mismo');
    const command = byPid.get(owner) ?? '';
    assert.ok(/\.app\/Contents\/MacOS\//.test(command) || existsSync(command.split(' ')[0]), `pid ${pid} → ${owner} es un ejecutable real`);
  }
});
