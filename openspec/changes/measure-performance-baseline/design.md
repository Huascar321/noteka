# Design

## Context

Motivación y alcance en `proposal.md`. Estado relevante al 17/11/2026:

- Equipo de referencia: Apple M1 Max, 64 GB, macOS 27.2. Las cifras sólo se
  comparan dentro del mismo equipo y versión de sistema.
- Ya existen piezas reutilizables:
  - `scripts/headless-bridge.mjs` con `@playwright/cli@0.1.22` y CLI Rust real
    sobre corpus sintético, incluido `refresh_benchmark_seed` de 1.000/8.000
    entidades;
  - `scripts/native-smoke.mjs`, protegido por `NOTEKA_NATIVE_SCREEN=1`, que
    corre el host bajo `sandbox-exec` sin red y con un workspace temporal;
  - la feature `native-smoke`, que demuestra el patrón de instrumentación
    ausente del binario normal.
- En modo dev, `dev_bundle.rs` relanza el host debug como un `Noteka.app`
  temporal y copia el ejecutable y los sidecars en cada inicio.
- El directorio temporal del usuario conserva ~180 MB de builds Swift de
  workers del 11/11 (`noteka-ocr-build`, `noteka-pdfkit-build`,
  `noteka-pdf-raster-build`) y carpetas `noteka-pre-migration-*` de pruebas.
- Sondeo del 17/11 sin privilegios:
  - `footprint -j` entrega la memoria física por proceso;
  - `ioreg -c AGXDeviceUserClient` expone `accumulatedGPUTime` por proceso
    creador;
  - `top -stats power` entrega el impacto energético;
  - `responsibility_get_pid_responsible_for_pid`, invocada desde Swift, atribuye
    los procesos XPC de WebKit (`ppid` 1) a su app responsable.
- Restricción vigente: las pruebas de UI son headless salvo autorización
  explícita para usar pantalla y foco.

## Goals / Non-Goals

**Goals:**

- Cifras reproducibles y comparables antes/después en el mismo equipo, con el
  entorno registrado junto a cada resultado.
- Cuatro niveles ejecutables por separado, para que la falta de permiso de
  pantalla no bloquee el resto.
- Costo cero en el binario normal y ningún dato personal en Git.

**Non-Goals:**

- Laboratorio estadístico: no se controla térmica ni frecuencia de CPU. Se usan
  repeticiones, mediana/p95 y una marca de ruido.
- Gate de CI o fallo automático por presupuesto. Eso llega cuando los
  presupuestos se acepten como requisitos.
- Automatizar Instruments. Las trazas manuales quedan como apoyo opcional.

## Decisions

### D1. Un punto de entrada con niveles

`scripts/measure-performance.mjs <static|headless|native|data>` escribe
`output/performance/<fecha>-<nivel>-<commit>.json`. `/output/performance/` se
agrega a `.gitignore`. Cada resultado incluye:

- commit y estado sucio, perfil, corpus y semilla;
- versiones de Rust, Node, WebKit del sistema y Playwright;
- hardware, macOS, carga media al iniciar y repeticiones.

*Alternativas:* scripts sueltos por métrica (descartado: metadatos
inconsistentes); harness en Rust (descartado: la mayoría de las métricas viven
en WebKit y en el sistema operativo).

### D2. Definición de métricas

- **Memoria:** `phys_footprint` de `footprint -j`, la cifra "Memoria" del Monitor
  de Actividad. Se reporta por proceso y como total del grupo Noteka. RSS no se
  usa: cuenta páginas compartidas e ignora la memoria comprimida.
- **CPU:** Δ de tiempo de CPU acumulado dividido por Δ de tiempo real, por
  proceso. No se usa `%cpu` de `ps`, que es un promedio con decaimiento.
- **GPU:** Δ de `accumulatedGPUTime` de los clientes AGX creados por procesos del
  grupo. Es best-effort; si la clave no existe, la métrica se marca no disponible
  y no se estima.
- **Energía:** promedio de `top -stats power` durante la ventana. Es una unidad
  relativa: sirve para comparar, no son vatios.
- **Arranque:** desde el spawn hasta la marca `noteka:home-ready`, emitida cuando
  Home muestra su primera lectura completa. Headless mide desde
  `navigationStart`. Se reportan cinco arranques tibios con mediana y máximo; el
  primero queda aparte, porque sin `purge` (requiere sudo) no hay arranque frío
  garantizado.
- **Fluidez:**
  - cuadros tardíos (>50 ms entre `requestAnimationFrame`) durante cada flujo,
    porque WebKit no implementa la Long Tasks API;
  - latencia desde el evento hasta el siguiente frame pintado (doble rAF), 30
    muestras por flujo, mediana y p95;
  - flujos: navegar las siete secciones, abrir una nota, tipear 200 caracteres
    en el editor, abrir y consultar Search, y abrir y cerrar Side peek.
- **Crecimiento de memoria:** memoria del grupo antes y después de 5 minutos de
  navegación guionada.
- **Disco:** bytes asignados (`blocks×512`), no aparentes. Se agrupan en:
  - artefactos: binario host, sidecars y `dist/`;
  - caches de build: `target/` por perfil y `node_modules`;
  - datos: SQLite, WAL, adjuntos, backups y caches WebKit;
  - temporales de Noteka en el directorio temporal del sistema.
- **Composición:**
  - bundle frontend: un plugin inline de Vite/Rolldown, en un build a un
    directorio temporal, toma `renderedLength` por paquete y calcula gzip/brotli
    con `zlib`;
  - binarios: tamaño de las secciones Mach-O con `size -m`. `cargo-bloat` queda
    opcional con autorización.

### D3. Atribución de procesos

Un helper Swift mínimo (`scripts/perf/responsible-pid.swift`) se compila en el
directorio de la corrida y resuelve el pid responsable con
`responsibility_get_pid_responsible_for_pid`. El grupo Noteka lo forman el host,
sus sidecars y los XPC de WebKit cuyo responsable es el host. En modo dev se
suman Node/Vite y la CLI de Tauri, porque también son costo del uso diario.

*Alternativa de respaldo:* diferencia del conjunto de procesos WebKit antes y
después del lanzamiento, marcada como menos confiable. *Descartado:*
`launchctl procinfo`, que requiere root.

### D4. Instrumentación sin costo en el binario normal

- El frontend emite `performance.mark` en el montaje del shell y en
  `noteka:home-ready`. Una marca cuesta microsegundos, no cambia el
  comportamiento y headless la lee con `run-code`.
- Una feature Cargo `native-perf` agrega un script de inicialización y un comando
  que imprime `NOTEKA_PERF {json}` con las marcas, y guía los escenarios nativos:
  navegar por los mismos controles del usuario y minimizar la ventana.
- Corrección de implementación (17/11): el binario normal no puede abrir un workspace
  sintético sin instrumentación ni sin tocar un almacén WebKit, así que todo el nivel nativo
  se mide con `native-perf`. En reposo la feature queda inerte: no agrega frames, timers ni
  lecturas; sólo un hilo bloqueado leyendo stdin y un `PerformanceObserver` que se desconecta
  tras el arranque.

*Alternativas:*

- reutilizar `native-smoke` (descartado: guiona aserciones, agrega `rusqlite` y
  perturba la medición);
- telemetría siempre activa (descartado: privacidad y costo permanente).

### D5. Aislamiento de datos en el nivel nativo

- Un workspace sintético en un directorio temporal fuera del checkout, sembrado
  con la CLI.
- Ejecución bajo `sandbox-exec (deny network*)`, como en `native-smoke`.
- La feature `native-perf` usa un almacén WebKit propio (identificador
  `dev.noteka.native-perf`). Así no toca `localStorage` ni las preferencias del
  usuario en `app.noteka.desktop`.
- Se miden dos modos con el mismo corpus: `tauri dev`, que es el uso diario
  actual, y release `--no-bundle`.
- Escenarios: arranque; reposo de Home con portada ASCII durante 60 s después de
  10 s de asentamiento; reposo en Notes; ventana minimizada; y la navegación de
  5 minutos. El estado sin foco no se mide, porque exige que otra app tome el
  foco del usuario.

### D6. Nivel de datos del usuario

Sólo lectura de tamaños y fechas de las carpetas de Noteka en
`~/Library/Application Support`, `Caches` y `WebKit` y del directorio temporal.
No abre SQLite ni lee contenido o nombres de archivos de adjuntos. El resultado
queda en `output/performance/` y se resume en el chat, nunca en Git.

*Alternativa descartada:* tamaños por tabla con `dbstat` sobre la base real,
porque abriría datos personales. Los tamaños por tabla se miden sólo en el
corpus sintético.

### D7. Presupuestos

La verificación propone, por métrica, un objetivo absoluto basado en la línea
base y una regla de no-regresión: la mediana no empeora más de 5% en el mismo
equipo. El usuario confirma los presupuestos antes de que un cambio posterior
los convierta en requisitos de la capability `resource-footprint`.

## Risks / Trade-offs

- [`responsibility_get_pid_responsible_for_pid` es SPI privada] → respaldo por
  diferencia de conjuntos y registro del método usado en cada resultado.
- [El WebKit headless de Playwright no es el WKWebView del sistema] → el nivel
  headless sólo compara contra sí mismo; las cifras absolutas de memoria y
  energía salen del nivel nativo.
- [Ruido de apps en segundo plano] → se registran la carga media y los procesos
  con más de 5% de CPU al inicio; la corrida se marca ruidosa si la carga supera
  un umbral fijado en la verificación.
- [La escena ASCII es aleatoria] → semilla fija si el renderer la admite;
  si no, más repeticiones, reportando la dispersión.
- [Compilar release ocupa disco] → se mide `target/release` y se ofrece
  `cargo clean --release` al terminar, salvo que el cambio siguiente lo reutilice.
- [La feature `native-perf` difiere del binario normal] → sólo agrega el script de
  inicialización, un comando y el hilo de stdin, y queda inerte en reposo. Se verifica
  que el binario normal no contenga `NOTEKA_PERF`.

## Migration Plan

No hay formatos persistentes, esquema, contratos ni datos que migrar. Para
revertir se eliminan el script, la feature y las marcas; los resultados en
`output/performance/` son descartables.

## Open Questions

- ¿La versión de WebKit de Playwright 0.1.22 coincide con la del sistema? Se
  registran ambas; no cambia el enfoque.
- ¿El umbral de carga para marcar una corrida como ruidosa? Se fija con las
  primeras corridas y se documenta en la verificación.
