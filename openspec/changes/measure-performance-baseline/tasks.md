# Tasks

Cambio sin deltas de spec (`skip_specs: true`): la trazabilidad es contra
`proposal.md` y las decisiones D1–D7 de `design.md`.

## 1. Base del arnés

- [x] 1.1 Crear `scripts/measure-performance.mjs` con los niveles `static|headless|native|data`, el formato de resultado y sus metadatos (D1). Agregar `/output/performance/` a `.gitignore`. Verificar que `--help` liste los niveles, que un resultado vacío incluya commit, entorno y versiones, y que `git check-ignore` cubra la carpeta.
- [x] 1.2 Escribir `docs/performance.md` con las métricas, unidades, métodos y límites de D2, y con los comandos de cada nivel. Verificar que cada comando documentado corra tal como está escrito.

## 2. Nivel estático

- [x] 2.1 Inventario de disco por categorías con bytes asignados (D2): artefactos, caches de build por perfil, `node_modules` y temporales de Noteka en el directorio temporal. Verificar contra `du -sk` en tres categorías, con una tolerancia de ±1%.
- [x] 2.2 Composición del bundle frontend mediante un plugin inline en un build a un directorio temporal: bytes por paquete, gzip y brotli, sin dependencias nuevas. Verificar que la suma por chunk coincida con los archivos emitidos y que `dist/` no cambie.
- [x] 2.3 Construir release con `npm run tauri build -- --no-bundle` y medir binarios y sidecars (tamaño y secciones con `size -m`). Verificar que el host release se registre aparte del debug.

## 3. Nivel de datos locales

- [x] 3.1 Inventario agregado de sólo lectura de las carpetas de Noteka en `Application Support`, `Caches`, `WebKit` y el directorio temporal: tamaño y fecha por categoría, sin abrir SQLite ni leer contenido (D6). Verificar sobre un árbol sintético que el resultado no contenga nombres de archivos de adjuntos y que sólo use `stat`.

## 4. Instrumentación y nivel headless

- [x] 4.1 Emitir `performance.mark` en el montaje del shell y en `noteka:home-ready` (D4). Verificar con `npm run build`, `npm run check` y `npm run test:headless-startup` sin regresiones, y verificar que la marca aparezca una sola vez por arranque.
- [x] 4.2 Implementar los flujos headless sobre el bridge con corpus de 1.000 y 8.000 entidades en WebKit y Chromium (D2): arranque, reposo con y sin portada visible, navegación, abrir nota, tipeo de 200 caracteres, Search, Side peek, cuadros tardíos y crecimiento de memoria. Verificar tres repeticiones completas con mediana, p95 y dispersión.

## 5. Nivel nativo

- [x] 5.1 Implementar el helper `scripts/perf/responsible-pid.swift` y el muestreo de memoria, CPU, GPU y energía del grupo Noteka (D2, D3), con respaldo por diferencia de conjuntos. Verificar la atribución con una app del sistema conocida y que la métrica GPU se marque "no disponible" cuando falte la clave.
- [x] 5.2 Agregar la feature `native-perf` con almacén WebKit propio, script de inicialización, salida `NOTEKA_PERF` y escenarios guiados (D4, D5). Verificar que el binario normal no contenga `NOTEKA_PERF` ni el comando, que `app.noteka.desktop` no cambie y que el workspace sintético quede fuera del checkout.
- [ ] 5.3 Con autorización explícita de pantalla (`NOTEKA_NATIVE_SCREEN=1`), medir los modos `tauri dev` y release `--no-bundle` con los escenarios de D5, sin red. Verificar cinco arranques tibios y tres ventanas de reposo por escenario. Sin autorización, registrar la tarea como pendiente con su motivo, sin estimar cifras.

## 6. Línea base y cierre

- [x] 6.1 Correr todos los niveles disponibles y escribir `docs/verification-performance-baseline.md` con:
  - entorno y corridas ruidosas marcadas;
  - cifras sintéticas, y los datos del usuario sólo resumidos fuera de Git;
  - las oportunidades de optimización ordenadas por impacto medido;
  - los presupuestos propuestos (D7).

  Verificar que cada cifra remita a un archivo de resultado conservado localmente.
- [x] 6.2 Actualizar la fila de la fase 9 en `docs/plan-noteka.md` con los cambios siguientes, ordenados según la línea base. Validar con `openspec validate measure-performance-baseline` y revisar el diff para que no queden datos personales ni cambios fuera de alcance.
- [x] 6.3 Medir `target/release` y ofrecer al usuario `cargo clean --release`, salvo que el cambio siguiente lo reutilice. Verificar el tamaño de `target/` antes y después si se limpia.

## Workflow follow-up

- El usuario confirma o ajusta los presupuestos propuestos antes de que un cambio posterior los convierta en requisitos de `resource-footprint`.
- Archivar el cambio cuando 1–6 estén verificadas. No hay deltas que sincronizar.
- Proponer el siguiente cambio de la fase 9 a partir de las oportunidades medidas.
