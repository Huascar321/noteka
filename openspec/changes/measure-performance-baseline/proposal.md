# Proposal

Estado: propuesta del 17/11/2026; implementación pendiente.

## Why

El 17/11/2026 el usuario abre una fase dedicada a que Noteka corra fluido, con
pocos recursos y poco espacio en su Mac. Hoy no hay una medición de la app
completa: sólo benchmarks del núcleo y contadores headless de recortes visuales.
Sin línea base, cualquier optimización —incluida una reescritura de la interfaz—
sería una apuesta. Este cambio inicia la fase 9 midiendo antes de tocar código.

Observaciones del 17/11 que motivan el orden, sin ser todavía una línea base:

- El uso diario es `npm run tauri dev`: host Rust debug, Vite sin empaquetar y
  Node residente. `bundle.active=false`; no existe una app instalada.
- Huella en disco del entorno: `target/` 2,5 GB (debug), `node_modules` 149 MB,
  `.git` 114 MB; datos de la app 402 MB más 65 MB de caché WebKit.
- Frontend de producción en un solo chunk JS de ~1 MB y CSS de ~207 KB.
- La guía de diseño ya registró que la portada ASCII de Home es el único consumo
  sostenido en reposo (WebKit headless: ~13% de un núcleo en WebContent y ~29%
  en el proceso GPU con la portada visible).

## What Changes

- Arnés de medición reproducible en cuatro niveles, cada uno con su permiso:
  - **estático**: tamaño de artefactos, dependencias y composición del bundle
    frontend y de binarios, sin abrir la app;
  - **headless**: WebKit/Chromium con el bridge de pruebas y corpus sintéticos de
    1.000 y 8.000 entidades: arranque hasta Home usable, CPU en reposo,
    heap JS, tareas largas, latencia de flujos clave y crecimiento de memoria;
  - **nativo**: host Tauri real en modo dev y release `--no-bundle` sobre un
    workspace sintético; memoria física por proceso, CPU, impacto energético y
    tiempo de arranque. Sólo corre con autorización explícita de pantalla;
  - **datos locales**: inventario agregado y de sólo lectura de las carpetas de
    Noteka del usuario por categoría, fuera de Git.
- Formato de resultados con entorno (hardware, macOS, commit, perfil, corpus),
  repeticiones y mediana/p95, en una carpeta ignorada por Git.
- Instrumentación mínima: marcas de rendimiento del frontend y una feature Cargo
  de medición que no existe en el binario normal.
- Documento de metodología, verificación con la línea base sintética y
  presupuestos propuestos para los cambios siguientes de la fase 9.
- Hoja de ruta: agregar la fase 9 al plan con cambios orientativos posteriores.

## Capabilities

### New Capabilities

Ninguna.

### Modified Capabilities

Ninguna: el cambio agrega medición, instrumentación de prueba y documentación.
No cambia el comportamiento observable de la app, del núcleo, de la CLI ni del
MCP. Los presupuestos se convertirán en requisitos cuando un cambio posterior
de la fase 9 los garantice (capability prevista: `resource-footprint`).

## Non-goals

- Optimizar: perfil release, app empaquetada para uso diario, división del
  bundle, compresión de assets, cadencia ASCII, vidrio o datos derivados quedan
  para cambios posteriores, medidos contra esta línea base.
- Borrar, deduplicar o migrar datos del usuario, backups o adjuntos.
- Reescribir la interfaz en otra tecnología. La línea base aporta datos para esa
  decisión; no la toma.
- Windows, CI, distribución firmada o publicación.
- Instalar dependencias nuevas. Herramientas opcionales como `cargo-bloat`
  requieren autorización aparte.

## Decisiones y dependencias

- **Decisión del usuario:** fase propia de rendimiento y huella (17/11/2026).
- **Elección propuesta:** medir primero; ninguna optimización sin comparación
  antes/después contra esta línea base.
- **Elección propuesta:** sin degradación visible (vidrio, animaciones, portada)
  salvo aprobación explícita del usuario en el cambio que la proponga.
- **Dependencia abierta:** el nivel nativo necesita autorización de pantalla y
  foco; sin ella el cambio cierra con estático, headless y datos, y deja el
  nivel nativo explícitamente pendiente.

## Impact

Scripts en `scripts/` y `tests/`, marcas de rendimiento en el frontend, feature
Cargo de medición en `src-tauri`, `.gitignore`, `docs/performance.md`, la
verificación y el plan. Sin cambios de esquema SQLite, contratos, operaciones,
dependencias ni workspaces personales. Compilar release ocupa espacio temporal
en `target/release`, que se mide y se puede limpiar.
