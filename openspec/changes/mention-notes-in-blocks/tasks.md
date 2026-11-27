# Tasks

## 1. Enlaces de mención

- [x] 1.1 Guardar y abrir enlaces internos de nota con validación estricta de destino.
- [x] 1.2 Agregar el selector de notas al escribir `@` en los editores de Tasks y Notes.
- [x] 1.3 Verificar inserción, navegación, guardado y casos de cancelación.

## Verification

- Chromium y WebKit verificaron inserción con teclado y puntero, Escape, correos como texto, guardado y reapertura. Capturas y trazas en `output/playwright/note-mentions/`.
- Las pruebas Rust verificaron la persistencia de enlaces válidos y el rechazo de destinos malformados.
