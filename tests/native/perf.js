// Escenarios de medición nativa (feature native-perf, scripts/perf/native.mjs). Datos sintéticos.
// No agrega frames ni timers en reposo: sólo actúa al recibir una orden del arnés.
(() => {
  const report = payload => window.__TAURI_INTERNALS__.invoke('perf_report', { report: payload });
  // Timers en vez de rAF: WebKit no entrega frames a una ventana tapada y la espera no terminaría.
  const tick = () => new Promise(done => setTimeout(done, 16));
  const state = () => ({ visibility: document.visibilityState, focused: document.hasFocus() });
  const settled = () => !document.querySelector('.workspace-tab-panel.active [aria-busy="true"]');
  const navButton = label => [...document.querySelectorAll('.desktop-sidebar nav[aria-label="Sections"] button')].find(button => button.textContent.trim() === label);
  async function waitFor(ready, timeout = 60000) {
    const start = performance.now();
    while (!ready()) { if (performance.now() - start > timeout) throw Error('timeout'); await tick(); }
  }
  async function navigate(label) {
    const button = navButton(label);
    if (!button) throw Error(`Sección missing: ${label}`);
    button.click();
    await tick();
    await waitFor(settled);
  }
  const sections = ['Home', 'Tasks', 'Notes', 'Projects', 'Tags', 'Goals', 'People'];
  window.__nPerf = {
    async step(command) {
      const [name, argument] = command.split(' ');
      try {
        if (name === 'navigate') { await navigate(argument); report({ event: 'ack', command, ...state() }); return; }
        if (name === 'state') { report({ event: 'ack', command, ...state() }); return; }
        if (name === 'soak') {
          const end = performance.now() + Number(argument) * 1000;
          let navigations = 0;
          while (performance.now() < end) for (const label of sections) { await navigate(label); navigations++; }
          await navigate('Home');
          report({ event: 'ack', command, navigations });
          return;
        }
        throw Error(`Orden desconocida: ${command}`);
      } catch (error) { report({ event: 'error', command, message: String(error) }); }
    },
  };
  // Arranque: al publicarse la marca de Home se informan las marcas con su origen (epoch ms).
  new PerformanceObserver((list, observer) => {
    if (!list.getEntries().some(entry => entry.name === 'noteka:home-ready')) return;
    observer.disconnect();
    const mark = name => performance.getEntriesByName(name)[0]?.startTime ?? null;
    report({ event: 'ready', time_origin: performance.timeOrigin, shell_mounted_ms: mark('noteka:shell-mounted'), home_ready_ms: mark('noteka:home-ready'), cover: document.querySelector('canvas.ascii-shark') ? 'ascii' : 'other', ...state() });
  }).observe({ type: 'mark', buffered: true });
})();
