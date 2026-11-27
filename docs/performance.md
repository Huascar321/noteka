# Medición de rendimiento y huella

Arnés de la fase 9 (`measure-performance-baseline`). Mide cuatro niveles por separado. Cada
nivel escribe un JSON en `output/performance/<fecha>-<nivel>-<commit>.json`, carpeta ignorada
por Git. Cada resultado registra commit y entradas sin commit, hardware, macOS, versiones de
Rust, Node, WebKit del sistema y Playwright, la carga media y los procesos ajenos con más de
5% de CPU al empezar. Las cifras sólo se comparan dentro del mismo equipo y versión de sistema.

```bash
node scripts/measure-performance.mjs --help
```

## Niveles

### Estático: no abre la app

```bash
node scripts/measure-performance.mjs static
```

- **Disco por categoría.** Bytes asignados (bloques × 512, como `du`), sin seguir symlinks y
  contando cada inodo una vez. Cubre:
  - artefactos: `dist/` y sidecars;
  - `target/` por perfil y `node_modules`;
  - repositorio: `.git`, `docs`, `openspec` y `public`;
  - temporales `noteka-*` del directorio temporal del sistema, agrupados sin su sufijo
    aleatorio;
  - navegadores de Playwright por versión en `~/Library/Caches/ms-playwright`, que usan las
    pruebas headless.
- **Copia por inicio en dev.** Tamaño del host debug más los sidecars, que `dev_bundle.rs`
  copia a un `.app` temporal en cada `tauri dev`.
- **Bundle frontend.** Un `vite build` a un directorio temporal, sin tocar `dist/`, con un
  plugin inline que lee `renderedLength` por módulo. Da los bytes, gzip (nivel 9) y brotli
  (calidad 11) de cada archivo emitido. `renderedLength` es previo a la minificación: el
  tamaño emitido de cada chunk se reparte por paquete en proporción, así que el reparto es
  una estimación.
- **Binarios.** Tamaño y segmentos Mach-O (`size -m`) de `target/{debug,release}` y de los
  sidecars. El host release sólo aparece después de compilarlo:

  ```bash
  npm run tauri build -- --no-bundle
  ```

  Ese build ocupa ~1,4 GB en `target/release`. Se libera con `cargo clean --release`.

### Headless: sin pantalla

```bash
node scripts/measure-performance.mjs headless
```

Opciones: `--engines=webkit,chromium`, `--sizes=1000,8000`, `--repetitions=3`,
`--idle-seconds=10`, `--keep`. Con `--keep` se conserva el workspace de cada sesión; si no,
se borra del temporal al terminar.

Funcionamiento:

- `@playwright/cli@0.1.22` carga el frontend de producción (`dist/`) en dos motores:
  - el WebKit de `ms-playwright`;
  - Chromium por el canal `chrome`, es decir, el Google Chrome instalado. El resultado
    registra su versión, porque Chrome se actualiza solo. El Chromium propio de esta versión
    de la CLI no está instalado, y descargarlo requiere autorización.

  El grupo de procesos es el WebKit de `ms-playwright`, o el Chrome lanzado con
  `--remote-debugging-pipe`, más sus helpers hijos. Sólo cuentan los procesos nuevos de la
  sesión, así que el Chrome propio del usuario queda fuera.
- El bridge de pruebas reenvía cada operación a la CLI Rust real (`target/debug/noteka`),
  bajo `sandbox-exec` sin red.
- Viewport de 1512×982 con DPR 1.
- Cada sesión crea un workspace sintético, lo siembra con el corpus de `scripts/perf/corpus.mjs`
  (1.000 u 8.000 entidades, las mismas del benchmark de refresco) y reconstruye el índice FTS
  con `search.rebuild`.

| Medida | Método |
| --- | --- |
| Arranque | `noteka:home-ready` (performance.mark) en 5 recargas con la ruta guardada |
| Reposo | Ventanas de 10 s con la portada visible en Home y en Notes. Frames de la app contados envolviendo `requestAnimationFrame`, sin agregar frames propios |
| CPU, GPU, energía y memoria del navegador | Grupo de procesos del navegador automatizado, con el muestreador del nivel nativo |
| Navegación | Siete secciones × 5 vueltas, desde el click hasta que no quede `aria-busy` y pinte el frame siguiente |
| Side peek | 15 aperturas y cierres desde Home |
| Search | ⌘K hasta el foco, consulta hasta los resultados y Enter hasta un editor editable; 10 veces. Las consultas usan títulos reales del corpus. El resultado se abre en Side peek, el modo configurado, que se cierra antes de medir memoria |
| Tipeo | 200 caracteres a 20 por segundo; latencia desde el `keydown` confiable hasta el frame siguiente al `input` |
| Cuadros tardíos | Huecos de más de 50 ms entre frames durante cada flujo. WebKit no implementa Long Tasks |
| Crecimiento de memoria | Memoria física del navegador antes y después de 70 navegaciones. En Chromium también `usedJSHeapSize` |

Límites del nivel headless:

- No es el WKWebView del sistema.
- La CLI arranca un proceso por operación, mientras que la app nativa llama al núcleo en
  proceso. Las latencias que leen datos incluyen ese costo.
- Sirve para comparar antes y después dentro del propio nivel. Las cifras absolutas de
  memoria y energía las da el nivel nativo.

### Nativo: usa la pantalla

```bash
NOTEKA_NATIVE_SCREEN=1 node scripts/measure-performance.mjs native
```

Opciones: `--modes=release,dev`, `--size=8000`, `--repetitions=3`, `--idle-seconds=60`,
`--settle-seconds=10`, `--soak-seconds=300`, `--keep`. Sin `--keep`, el workspace sintético
se borra al terminar.

La ventana debe estar visible y con foco: no uses la Mac durante la corrida ni dejes una app
en pantalla completa. Tapada u oculta, WebKit pausa frames y la portada. Por eso la ventana de
medición va siempre al frente y en todos los escritorios. Antes de cada ventana de reposo se
trae al frente y se registran visibilidad y foco al empezar y al terminar; las ventanas que
no cumplen se reintentan hasta tres veces y quedan fuera del resumen. Un arranque sin `ready`
en 60 s se trae al frente y se marca inválido.

Ejecutalo sólo con autorización explícita del usuario para usar su pantalla. El nivel:

- Compila el host con la feature `native-perf`. En release usa además `custom-protocol` y el
  `dist/` recién construido; en dev, el host debug carga Vite.
- Crea un workspace sintético fuera del checkout y lo abre en un almacén WebKit propio
  (`data_store_identifier`). No toca `app.noteka.desktop` ni el workspace del usuario.
- Corre el host bajo `sandbox-exec` sin red. En dev sólo se permite loopback para Vite. Los XPC
  de WebKit los lanza launchd y no heredan el sandbox.

Escenarios por modo:

- 5 arranques (el primero se informa aparte, porque sin `purge` no hay arranque frío
  garantizado);
- en 3 de ellos: reposo de 60 s en Home con portada, en Notes y con la ventana minimizada,
  cada uno tras 10 s de asentamiento;
- en uno: 5 minutos de navegación con la memoria antes y después.

El grupo Noteka lo forman el host y sus descendientes, los XPC de WebKit cuyo responsable es
el host y, en dev, el árbol de Vite. Para atribuir los XPC, `scripts/perf/responsible-pid.swift`
usa la SPI `responsibility_get_pid_responsible_for_pid`, la misma con la que el Monitor de
Actividad agrupa procesos; no requiere root.

Las compilaciones con `native-perf` reemplazan `target/<perfil>/noteka-desktop`.
`npm run tauri dev` y `npm run tauri build` vuelven a compilar el binario normal. El modo dev
medido no incluye la copia al `.app` temporal ni el proceso CLI de `tauri dev`.

### Datos locales: sólo lectura

```bash
node scripts/measure-performance.mjs data
```

Tamaños y fechas de las carpetas de Noteka:

- Application Support, con los workspaces como etiquetas anónimas y su desglose en SQLite,
  WAL/SHM, adjuntos y otros;
- backups, carpetas previas a migración, Caches y almacenes WebKit;
- temporales `noteka-*`.

Sólo usa `readdir` y `lstat`: no abre SQLite ni archivos y no emite nombres de adjuntos,
backups ni workspaces. El resultado queda fuera de Git; resumilo al usuario, no lo copies a
la documentación.

## Métricas

| Métrica | Unidad | Fuente | Notas |
| --- | --- | --- | --- |
| Memoria | bytes | `footprint -j` → `phys_footprint`; total del grupo deduplicado | Es la cifra "Memoria" del Monitor de Actividad. No se usa RSS |
| CPU | % de un núcleo | Δ de `ps -o time` / Δ de tiempo real, por proceso | No se usa `%cpu` de `ps`, que es un promedio con decaimiento |
| GPU | % del tiempo | Δ de `accumulatedGPUTime` en `ioreg -c AGXDeviceUserClient`, por pid creador | Best-effort: "no disponible" si falta la clave; nunca se estima |
| Energía | impacto relativo | `top -l 2 -s N -stats pid,power`, segunda muestra | Sirve para comparar, no son vatios |
| Arranque | ms | Nativo: `timeOrigin + noteka:home-ready − spawn`. Headless: desde `navigationStart` | La marca se emite tras las seis lecturas iniciales y el frame pintado |
| Latencia | ms | Mediana y p95 por flujo | Las repeticiones se agregan con mediana, p95 y dispersión |

`noteka:shell-mounted` y `noteka:home-ready` (`src/lib/perf-marks.ts`) se emiten una vez por
documento y cuestan microsegundos. El resto de la instrumentación nativa sólo existe con la
feature `native-perf`.

## Pruebas del arnés

```bash
node --test tests/performance-data-inventory.mjs tests/performance-sampler.mjs
```

- El inventario de datos no abre archivos y no expone nombres sentinela.
- Los parsers de `ps`, `ioreg`, `top` y `footprint` funcionan, y la GPU se marca "no
  disponible" cuando falta la clave.
- Los XPC de WebKit en ejecución se atribuyen a apps reales.
