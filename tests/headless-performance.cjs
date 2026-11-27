// Flujos headless de la línea base de rendimiento (scripts/perf/headless.mjs). Corpus sintético.
async page => {
  page.setDefaultTimeout(120000);
  const origin = new URL(page.url()).origin;
  const params = new URLSearchParams(new URL(page.url()).hash.slice(1));
  const size = Number(params.get('size'));
  const idleSeconds = Number(params.get('idle') || 10);
  const browser = page.context().browser().browserType().name();
  const errors = [];
  page.on('pageerror', error => errors.push(error.message));
  await page.context().route('**/*', route => new URL(route.request().url()).origin === origin ? route.continue() : route.abort());
  await page.addInitScript(() => {
    let next = 1;
    window.isTauri = true;
    window.__TAURI_EVENT_PLUGIN_INTERNALS__ = { unregisterListener() {} };
    window.__TAURI_INTERNALS__ = { transformCallback() { return next++; }, unregisterCallback() {}, async invoke(command, args = {}) {
      if (command === 'operate') return (await fetch('/__test__/operate', { method: 'POST', headers: { 'content-type': 'application/json' }, body: JSON.stringify(args.request) })).json();
      if (['pending_edits', 'close_confirmed', 'plugin:event|listen', 'plugin:event|unlisten'].includes(command)) return next++;
      throw Error('Unexpected IPC: ' + command);
    } };
    localStorage.setItem('noteka.peek-mode.v1', 'side');
    // Conteo pasivo de frames de la app: envuelve rAF sin agregar frames propios.
    const perf = window.__perf = { appFrames: new Set(), countApp: false, probe: null, keydown: 0, typing: [] };
    const raf = window.requestAnimationFrame.bind(window);
    window.requestAnimationFrame = callback => raf(time => { if (perf.countApp) perf.appFrames.add(time); callback(time); });
    perf.rawRaf = raf;
    addEventListener('keydown', event => { perf.keydown = event.timeStamp; }, true);
    const afterPaint = () => new Promise(done => raf(() => setTimeout(done, 0)));
    perf.afterPaint = afterPaint;
    // Latencia de tipeo: desde el keydown confiable hasta el frame siguiente al input.
    addEventListener('input', () => { if (!perf.recordTyping) return; const start = perf.keydown; afterPaint().then(() => perf.typing.push(performance.now() - start)); }, true);
    perf.startProbe = () => { const gaps = []; let last = performance.now(), on = true; const loop = time => { gaps.push(time - last); last = time; if (on) raf(loop); }; raf(loop); perf.probe = { gaps, stop: () => { on = false; return gaps; } }; };
    perf.waitFor = async (ready, timeout = 60000) => {
      const start = performance.now();
      while (!ready()) { if (performance.now() - start > timeout) throw Error('timeout'); await new Promise(done => raf(done)); }
    };
    perf.act = async (action, ready) => {
      const start = performance.now();
      action();
      await new Promise(done => raf(done));
      await perf.waitFor(ready);
      await afterPaint();
      return performance.now() - start;
    };
    perf.settled = () => !document.querySelector('.workspace-tab-panel.active [aria-busy="true"]');
    perf.navButton = label => [...document.querySelectorAll('.desktop-sidebar nav[aria-label="Sections"] button')].find(button => button.textContent.trim() === label);
  });
  const control = async (step, input = {}) => {
    const response = await page.request.post(origin + '/__test__/control', { data: { step, input } });
    if (!response.ok()) throw Error(step + ': ' + await response.text());
    return response.json();
  };
  const summarize = values => { const sorted = [...values].sort((a, b) => a - b); return { n: sorted.length, median: sorted[Math.floor((sorted.length - 1) / 2)], p95: sorted[Math.min(sorted.length - 1, Math.ceil(0.95 * sorted.length) - 1)], max: sorted.at(-1) }; };
  const lateFrames = gaps => ({ frames: gaps.length, late_over_50ms: gaps.filter(gap => gap > 50).length, worst_ms: Math.round(Math.max(0, ...gaps)) });
  const heap = () => page.evaluate(() => performance.memory?.usedJSHeapSize ?? null);
  const result = { browser, size, startups: [], idle: {}, flows: {}, memory: {} };
  let stage = 'setup';
  try {

  // Workspace sintético creado por el núcleo real y sembrado con el corpus compartido.
  await control('configure', { theme: 'dark', phase: 'main' });
  const info = await control('init');
  await page.goto(`${origin}/#perf`);
  await page.evaluate(() => { const peek = localStorage.getItem('noteka.peek-mode.v1'); localStorage.clear(); localStorage.setItem('noteka.peek-mode.v1', peek); });
  await page.reload();
  await page.locator('#workspace-path').fill(info.path);
  await page.getByRole('button', { name: 'Create workspace', exact: true }).click();
  await page.locator('.workspace-tab-panel.active .home').waitFor();
  result.corpus = await control('refresh_benchmark_seed', { total: size });
  // El corpus se inserta por SQL: se reconstruye el índice FTS con la operación pública del núcleo.
  const rebuilt = await page.evaluate(workspace => window.__TAURI_INTERNALS__.invoke('operate', { request: { workspace, command: { operation: 'search.rebuild', input: {} } } }), info.path);
  if (!rebuilt.ok) throw Error('search.rebuild: ' + JSON.stringify(rebuilt.error));

  stage = 'startups';
  // Arranques tibios: la ruta guardada abre el workspace como en el uso diario.
  for (let i = 0; i < 5; i++) {
    await page.reload();
    await page.waitForFunction(() => performance.getEntriesByName('noteka:home-ready').length > 0);
    await page.waitForTimeout(1500);
    result.startups.push(await page.evaluate(() => ({
      shell_mounted_ms: performance.getEntriesByName('noteka:shell-mounted')[0]?.startTime ?? null,
      home_ready_ms: performance.getEntriesByName('noteka:home-ready')[0].startTime,
      home_ready_marks: performance.getEntriesByName('noteka:home-ready').length,
    })));
  }
  if (result.startups.some(startup => startup.home_ready_marks !== 1)) throw Error('noteka:home-ready debe emitirse una vez por arranque');

  stage = 'idle';
  const idle = async name => {
    await page.waitForTimeout(3000);
    await page.evaluate(() => { window.__perf.appFrames.clear(); window.__perf.countApp = true; });
    await control('perf_window_start', { name, seconds: idleSeconds });
    await page.waitForTimeout(idleSeconds * 1000);
    const process = await control('perf_window_end', { name });
    const frames = await page.evaluate(() => { window.__perf.countApp = false; return window.__perf.appFrames.size; });
    result.idle[name] = { seconds: idleSeconds, app_frames_per_second: Math.round(frames / idleSeconds * 10) / 10, ...process };
  };
  result.cover = await page.evaluate(() => document.querySelector('canvas.ascii-shark') ? 'ascii' : document.querySelector('.home-cover-photo') ? 'photo' : 'none');
  await idle('home-cover-visible');
  await page.evaluate(() => window.__perf.act(() => window.__perf.navButton('Notes').click(), window.__perf.settled));
  await idle('notes-no-cover');

  stage = 'navigation';
  // Navegación por las siete secciones, cinco vueltas.
  const sections = ['Home', 'Tasks', 'Notes', 'Projects', 'Tags', 'Goals', 'People'];
  await page.evaluate(() => window.__perf.startProbe());
  const navigation = [];
  for (let round = 0; round < 5; round++) for (const label of sections) {
    navigation.push(await page.evaluate(label => window.__perf.act(() => window.__perf.navButton(label).click(), window.__perf.settled), label));
  }
  result.flows.navigation = { ...summarize(navigation), ...lateFrames(await page.evaluate(() => window.__perf.probe.stop())) };

  stage = 'side-peek';
  // Side peek: abrir y cerrar desde Home.
  await page.evaluate(() => window.__perf.act(() => window.__perf.navButton('Home').click(), window.__perf.settled));
  await page.locator('.home-item .home-open').first().waitFor();
  await page.evaluate(() => window.__perf.startProbe());
  const peekOpen = [], peekClose = [];
  for (let i = 0; i < 15; i++) {
    peekOpen.push(await page.evaluate(i => {
      const items = document.querySelectorAll('.home-item .home-open');
      return window.__perf.act(() => items[i % items.length].click(), () => !!document.querySelector('.peek-side .title-input'));
    }, i));
    await page.waitForTimeout(300);
    peekClose.push(await page.evaluate(() => window.__perf.act(
      () => [...document.querySelectorAll('button')].find(button => button.getAttribute('aria-label') === 'Close peek' || button.textContent.trim() === 'Close peek').click(),
      () => !document.querySelector('.workspace-tab-panel.peek:not(.peek-hidden)') && !document.querySelector('.peek-side .title-input'))));
    await page.waitForTimeout(300);
  }
  const peekFrames = lateFrames(await page.evaluate(() => window.__perf.probe.stop()));
  result.flows.side_peek_open = summarize(peekOpen);
  result.flows.side_peek_close = { ...summarize(peekClose), ...peekFrames };

  stage = 'search';
  // Search: abrir con ⌘K, consultar y abrir el primer resultado.
  const searchOpen = [], searchQuery = [], openNote = [];
  const since = () => page.evaluate(() => performance.now() - window.__perf.keydown);
  await page.evaluate(() => window.__perf.startProbe());
  for (let i = 0; i < 10; i++) {
    stage = 'search-open';
    await page.keyboard.press('Meta+k');
    await page.evaluate(() => window.__perf.waitFor(() => document.activeElement?.getAttribute('aria-label') === 'Search workspace'));
    await page.evaluate(() => window.__perf.afterPaint());
    searchOpen.push(await since());
    stage = 'search-query';
    // Títulos reales del corpus: las notas ocupan los índices [30%, 80%) del total.
    await page.keyboard.type(`Synthetic note ${Math.floor(size * 0.3) + 17 + i}`);
    await page.evaluate(() => window.__perf.waitFor(() => document.querySelector('#context-search-results')?.getAttribute('aria-busy') === 'false' && document.querySelector('#context-search-results [role="option"]')));
    await page.evaluate(() => window.__perf.afterPaint());
    searchQuery.push(await since());
    stage = 'search-enter';
    await page.keyboard.press('ArrowDown');
    await page.keyboard.press('Enter');
    await page.evaluate(() => window.__perf.waitFor(() => !document.querySelector('dialog[open]') && document.querySelector('.noteka-document[contenteditable="true"]') && window.__perf.settled(), 20000));
    await page.evaluate(() => window.__perf.afterPaint());
    openNote.push(await since());
  }
  const searchFrames = lateFrames(await page.evaluate(() => window.__perf.probe.stop()));
  result.flows.search_open = summarize(searchOpen);
  result.flows.search_query = summarize(searchQuery);
  result.flows.open_note_from_search = { ...summarize(openNote), ...searchFrames };

  stage = 'typing';
  // Tipeo de 200 caracteres en el editor de la nota abierta, a ~20 teclas por segundo.
  const editor = page.locator('.noteka-document[contenteditable="true"]').first();
  await editor.click();
  await page.keyboard.press('End');
  await page.evaluate(() => { window.__perf.typing = []; window.__perf.recordTyping = true; window.__perf.startProbe(); });
  await page.keyboard.type('rendimiento medido '.repeat(11).slice(0, 200), { delay: 50 });
  await page.waitForTimeout(500);
  const typing = await page.evaluate(() => { window.__perf.recordTyping = false; return { latencies: window.__perf.typing, gaps: window.__perf.probe.stop() }; });
  result.flows.typing = { ...summarize(typing.latencies), ...lateFrames(typing.gaps) };
  await page.keyboard.press('Meta+s');
  await page.waitForTimeout(1500);
  // Search abre la nota en Side peek; con el peek ancho el sidebar se oculta. Se cierra antes de navegar.
  const closePeek = page.getByRole('button', { name: 'Close peek', exact: true });
  if (await closePeek.isVisible()) {
    await closePeek.click();
    if (await page.getByRole('dialog', { name: 'You have unsaved changes' }).isVisible()) await page.getByRole('button', { name: 'Discard', exact: true }).click();
  }
  await page.waitForFunction(() => !document.querySelector('.workspace-tab-panel.peek:not(.peek-hidden)') && window.__perf.navButton('Home'));

  stage = 'soak';
  // Crecimiento de memoria: diez vueltas de navegación.
  result.memory.before = { ...(await control('perf_footprint')), js_heap_bytes: await heap() };
  for (let round = 0; round < 10; round++) for (const label of sections) {
    await page.evaluate(label => window.__perf.act(() => window.__perf.navButton(label).click(), window.__perf.settled), label);
    if (await page.getByRole('dialog', { name: 'You have unsaved changes' }).isVisible()) await page.getByRole('button', { name: 'Discard', exact: true }).click();
  }
  await page.waitForTimeout(2000);
  result.memory.after = { ...(await control('perf_footprint')), js_heap_bytes: await heap() };
  result.memory.navigations = sections.length * 10;
  result.page_errors = errors;
  } catch (error) {
    const dom = await page.evaluate(() => ({ dialogs: [...document.querySelectorAll('dialog[open]')].map(d => d.getAttribute('aria-label') || d.className).join('|'), documents: document.querySelectorAll('.noteka-document').length, editable: document.querySelectorAll('.noteka-document[contenteditable="true"]').length, busy: [...document.querySelectorAll('.workspace-tab-panel.active [aria-busy="true"]')].map(e => e.className || e.tagName).join('|'), panel: document.querySelector('.workspace-tab-panel.active')?.className, heading: document.querySelector('.workspace-tab-panel.active h1, .workspace-tab-panel.active .title-input')?.textContent?.slice(0, 40) ?? document.querySelector('.workspace-tab-panel.active .title-input')?.value })).catch(() => ({}));
    throw Error(`Etapa ${stage}: ${error.message} ${JSON.stringify(dom)}`);
  }
  await control('finish', { ok: true, perf: result });
}
