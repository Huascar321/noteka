# Tasks

## 1. Selector de Status

- [x] 1.1 Implementar el menú compartido en el detalle de Task y actualizar la guía visual.
- [x] 1.2 Actualizar y ejecutar las comprobaciones afectadas, verificar teclado y persistencia, y capturar el resultado en ambos temas.

## Verification

- Build aprobado con cero diagnósticos de Svelte. OpenSpec estricto aprobado.
- Playwright verificó el material compartido, teclado y puntero, guardado en SQLite sintético, vista de 420 px, reposicionamiento y alternativas de accesibilidad en Chromium y WebKit. Las capturas y trazas están en `output/playwright/task-status/`.
- Pasaron los recorridos de adopción de vidrio en Chromium y WebKit y los de Due y Project Board en Chromium. La composición de la ventana Tauri queda pendiente de verificación directa.
