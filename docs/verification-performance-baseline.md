# Verificación: línea base de rendimiento y huella — 17/11/2026

Cambio `measure-performance-baseline`, primera entrega de la fase 9. Arnés y métodos en
[performance.md](performance.md). Todas las cifras son sintéticas o del entorno de
desarrollo. El inventario de los datos personales del usuario se resumió en la conversación y
no figura acá. Los JSON citados viven en `output/performance/`, ignorado por Git.

## Entorno y ruido

- Equipo: Apple M1 Max, 10 núcleos, 64 GB; macOS 27.2.
- Versiones: WebKit del sistema 22625.2.8.11.9, Chrome 157.0.8103.51, rustc 1.99.0, Node
  22.22.3, `@playwright/cli@0.1.22`.
- Código: commit `5c61dc2` más los cambios de esta entrega sin commit.
- **Todas las corridas son ruidosas** (`noisy: true`). La carga media de 1 minuto estuvo entre
  6 y 15 al empezar, con OrbStack Helper entre 176% y 250% de CPU, WindowServer ~70% y otros
  procesos del usuario. Las cifras de CPU por proceso son tiempo de CPU propio y resisten la
  contención. Las latencias y los frames por segundo pueden empeorar con ella.
- Pendiente: una corrida limpia con OrbStack detenido para fijar la referencia definitiva.

## Qué se verificó

| Comprobación | Resultado |
| --- | --- |
| `--help`, nivel inválido, resultado vacío con metadatos y `git check-ignore` | OK |
| Inventario contra `du -sk` (`dist`, `node_modules`, `target/debug`) | Coincide al 0,1 MB |
| Composición del bundle: build temporal, `dist/` intacto | Archivos y fechas de `dist/` sin cambios |
| Inventario de datos sin abrir archivos ni exponer nombres | `tests/performance-data-inventory.mjs` |
| Parsers `ps`/`ioreg`/`top`/`footprint`; GPU "no disponible" sin clave; atribución WebKit → apps reales | `tests/performance-sampler.mjs`, 6/6 |
| Marcas: `npm run build` (incluye `svelte-check`: 0 errores), `npm run test:headless-startup` (7 checks) | OK |
| `noteka:home-ready` una vez por arranque | 60/60 arranques headless |
| Refactor del bridge al corpus compartido | El benchmark de refresco reproduce 2.200/17.600 relaciones |
| Headless completo | 12/12 sesiones: 2 motores × 2 corpus × 3 repeticiones, 0 errores de página |
| `native-perf` ausente del binario normal | Release normal: 0 `NOTEKA_PERF`, 0 `perf_report`, 0 identificador de almacén. Debug con la feature: 3, 2 y 1 |
| `native-smoke` + `native-perf` | Error de compilación intencional |
| clippy del crate desktop, con y sin la feature | Sin avisos nuevos; persisten los 6 avisos previos de `noteka-core` |
| Workspace sintético nativo (8.000 entidades + `search.rebuild`) | Creado fuera del checkout en 17 s y eliminado |
| **Nivel nativo (5.3) y aislamiento en ejecución (5.2)** | **Pendientes: requieren autorización de pantalla** |

## Disco: entorno de desarrollo

Resultado `20261117T072211Z-static-5c61dc2.json`, tras los builds de esta verificación.

| Categoría | Tamaño | Observación |
| --- | ---: | --- |
| `target/debug` | 3.683 MB | 2.582 MB antes de los builds de medición; con clippy y `native-perf` creció ~1,1 GB |
| `target/release` | 1.498 MB | Sólo por medir release. Se conserva porque el nivel nativo (5.3) lo reutiliza; después, `cargo clean --release` lo libera |
| `node_modules` | 149 MB | |
| `.git` | 114 MB | |
| `docs` | 68 MB | Screenshots de evidencia |
| Navegadores de Playwright | 2.208 MB | Tres Chromium con sus headless shells (1.619 MB) y dos WebKit (587 MB). La CLI 0.1.22 no usa esos Chromium: espera `chromium-1247` |
| Temporales `noteka-*-build` | 361 MB en 9 carpetas | Ver hallazgo 2 |
| Copia por inicio en dev | 77 MB | Host debug (66 MB) + sidecars, copiados a un `.app` temporal en cada `tauri dev` |

### Artefactos de la app

| Artefacto | Tamaño |
| --- | ---: |
| Host release (`noteka-desktop`) | 26,9 MB (`__TEXT` 19,3 MB, `__LINKEDIT` 6,3 MB) |
| Sidecars | 10,7 MB (PDF 7,3, XLSX 3,0; OCR, PDFKit y raster 0,1–0,2 cada uno) |
| Frontend `dist/` | 4,4 MB, de los cuales `home-cover.png` ocupa 3,2 MB |
| JS principal | 992 KB (292 KB gzip, 238 KB brotli) en un solo chunk |
| CSS | 202 KB (34 KB gzip) |

Reparto estimado del chunk principal:

- `src/lib`: 532 KB;
- editor (ProseMirror y Tiptap): ~280 KB;
- `svelte`: 85 KB;
- `linkifyjs`: 16 KB.

El editor se descarga y evalúa al arrancar, aunque Home no lo use.

Sin firma ni bundling, una app release mediría ~38 MB: host más sidecars, con `dist/` ya
embebido en el host por `custom-protocol`. Es una estimación, no un `.app` medido.

## Headless

Resultado `20261117T072114Z-headless-5c61dc2.json`. Viewport 1512×982, DPR 1. Valores:
mediana entre repeticiones de la mediana y el p95 de cada sesión.

### Reposo

10 s después de 3 s de asentamiento. CPU, GPU y memoria del grupo de procesos del navegador.

| Motor / corpus | Home con portada ASCII | Notes, sin portada |
| --- | --- | --- |
| WebKit 1.000 | 81 fps · CPU 42,9% · GPU 1,8% · 321 MB | 0 fps · CPU 0,2% · 226 MB |
| WebKit 8.000 | 79 fps · CPU 52,4% · GPU 2,9% · 384 MB | 0 fps · CPU 8,8% (0,2–19,6) · 256 MB |
| Chromium 1.000 | 82 fps · CPU 48,8% · GPU 7,2% · 478 MB | 0 fps · CPU 0,7% · 295 MB |
| Chromium 8.000 | 77 fps · CPU 48,2% · GPU 7,8% · 494 MB | 0 fps · CPU 0,7% · 294 MB |

Desglose en WebKit con 8.000 entidades y portada visible:

- proceso GPU de WebKit: 27% de CPU;
- WebContent: 16%;
- UI de Playwright: 4,5%.

El impacto energético total es 39,8 con portada y 0 en Notes. Coincide con la proporción
registrada antes en [design-system.md](design-system.md).

### Arranque y flujos

| Medida (ms) | WebKit 1k | WebKit 8k | Chromium 1k | Chromium 8k |
| --- | ---: | ---: | ---: | ---: |
| Home usable (`home-ready`), mediana | 450 | 647 | 444 | 432 |
| Navegación, mediana / p95 | 99 / 343 | 193 / **1.133** | 78 / 261 | 162 / **981** |
| Side peek: abrir | 208 | 236 | 66 | 66 |
| Side peek: cerrar | 395 | 347 | 295 | 296 |
| Search: abrir con ⌘K | 113 | 119 | 52 | 52 |
| Search: consulta (incluye 160 ms de debounce) | 232 | 228 | 227 | 225 |
| Abrir nota desde Search | 406 | 433 | 298 | 299 |
| Tipeo: mediana / p95 | 12 / 19 | 12 / 20 | 12 / 18 | 12 / 19 |

Cuadros de más de 50 ms (mediana por sesión):

- WebKit: 118–127 en 15 ciclos de abrir y cerrar Side peek, 30–34 en 10 ciclos de Search
  y apertura, 8–10 en 35 navegaciones;
- Chromium: 0 en todos los flujos;
- tipeo: 0 en ambos motores.

Memoria tras 70 navegaciones:

- `phys_footprint` oscila entre −119 y +97 MB por la compresión y la recolección: no permite
  afirmar una fuga;
- el heap JS de Chromium crece 12,6–13,8 MB.

Benchmark de refresco existente, sobre el bridge corregido: p50 221/317 ms, p95 259/347 ms
(1.000/8.000 entidades). Resultado `20261117T-refresh-benchmark-5c61dc2.json`.

Límites:

- La CLI arranca un proceso por operación, mientras que la app nativa llama al núcleo en
  proceso. Toda cifra que lee datos (arranque, navegación, Search) incluye ese costo.
- La comparación sirve dentro de este nivel. La memoria y la energía absolutas de la app
  saldrán del nivel nativo.

## Nativo

Pendiente (tarea 5.3). Necesita autorización explícita del usuario para abrir la ventana real:

```bash
NOTEKA_NATIVE_SCREEN=1 node scripts/measure-performance.mjs native
```

Sin esas cifras no se afirma cuánto consume la app real, ni cuánto se ahorra con release
frente a dev.

## Hallazgos ordenados por impacto medido

1. **La portada ASCII es casi todo el consumo en reposo.** Con Home visible y sin interacción,
   el navegador usa 43–52% de un núcleo, ~80 fps y energía 39,8. En Notes usa 0,2–0,7% y
   energía 0.
   - También pesa en memoria: +95–128 MB en WebKit y +183–200 MB en Chromium frente a Notes.
   - Reducirlo cambia lo que se ve (cadencia, pausa por inactividad o calidad), así que
     requiere una decisión visual del usuario.
2. **Cada `tauri dev` deja 90–120 MB de caché Swift en el temporal.** Los scripts
   `prepare-{ocr,pdfkit,pdf-raster}-worker.mjs` crean la caché con `mkdtemp` sin borrarla y
   recompilan los tres workers en cada inicio. Hay 361 MB acumulados desde el 11/11, más el
   tiempo de compilación. Ya aceptan `NOTEKA_TEST_TMP`, lo que permite una corrección acotada.
3. **El uso diario en modo dev es el más caro.** Cada inicio:
   - compila los workers Swift;
   - copia 77 MB al `.app` temporal;
   - corre el host Rust sin optimizar;
   - mantiene Vite y Node residentes.

   Además, `target/` ocupa 2,6–3,7 GB sólo en debug. La diferencia de recursos contra
   release está pendiente del nivel nativo.
4. **La navegación tiene picos de ~1 s con 8.000 entidades** (p95 981–1.133 ms, mediana
   162–193 ms) en ambos motores. Falta el desglose por sección para localizar la vista
   lenta. Parte del costo es la CLI por operación del bridge.
5. **En WebKit las animaciones de overlays pierden cuadros.**
   - Cada ciclo de abrir y cerrar Side peek deja ~8 cuadros tardíos, y cerrarlo tarda
     ~350–395 ms.
   - Cada ciclo de Search y apertura deja ~3.
   - Chromium hace los mismos flujos sin cuadros tardíos y abre Side peek ~3 veces más rápido.

   Es un costo de WebKit (vidrio, blur o recortes) que hay que perfilar en el WKWebView
   nativo.
6. **Caches de herramientas fuera del repo.** Los Chromium de Playwright que la CLI ya no usa
   ocupan ~1,6 GB. Borrarlos es decisión del usuario.
7. **Bundle frontend.** Un solo chunk de 992 KB que incluye el editor (~280 KB) en el
   arranque, más una portada PNG de 3,2 MB. La división del editor y un formato de imagen
   más liviano son candidatos de bajo riesgo. Su efecto en el arranque se mide antes y
   después.
8. **El tipeo ya es fluido**: 12 ms de mediana, p95 ≤ 20 ms y 0 cuadros tardíos en ambos
   motores. No es prioridad.

## Presupuestos propuestos

Requieren confirmación del usuario y no son requisitos todavía. Regla general: en el mismo
equipo, ninguna mediana empeora más de 5% frente a esta línea base.

| Métrica | Línea base headless | Objetivo propuesto |
| --- | --- | --- |
| CPU en reposo, Home con portada | 43–52% de un núcleo | ≤ 10% sin degradación visible aprobada; con pausa por inactividad, ≤ 1% tras la pausa |
| CPU en reposo, sin portada | 0,2–0,7% | ≤ 1% |
| Temporales por inicio de `tauri dev` | 90–120 MB | 0 MB acumulados |
| Navegación p95 con 8.000 entidades | 981–1.133 ms | ≤ 300 ms |
| Cuadros tardíos por ciclo de Side peek (WebKit) | ~8 | ≤ 1 |
| Home usable con 8.000 entidades | 432–647 ms | ≤ 400 ms headless; el objetivo nativo se fija con 5.3 |
| Tipeo p95 | 18–20 ms | ≤ 25 ms (conservar) |
| Memoria y energía nativas | Pendiente | Se fijan con la línea base nativa |

## Archivos

- [`scripts/measure-performance.mjs`](../scripts/measure-performance.mjs) y `scripts/perf/`:
  `common`, `static`, `data`, `headless`, `native`, `sampler`, `corpus` y
  `responsible-pid.swift`.
- [`tests/headless-performance.cjs`](../tests/headless-performance.cjs) y
  `tests/native/perf.js`.
- Pruebas del arnés: `tests/performance-data-inventory.mjs` y
  `tests/performance-sampler.mjs`.
- `src/lib/perf-marks.ts`, con las marcas en `App.svelte` y `HomePanel.svelte`.
- Feature `native-perf`: `src-tauri/src/perf.rs`, `lib.rs`, `main.rs` y `Cargo.toml`.
- Bridge: `scripts/headless-bridge.mjs` usa el corpus compartido y acepta pasos `perf_*`.
