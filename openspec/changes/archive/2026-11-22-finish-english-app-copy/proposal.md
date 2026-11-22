## Why

Al intentar crear una tarea vacía aparece un error en español. Otros mensajes del núcleo y etiquetas de la interfaz también mezclan idiomas.

## What Changes

- Usar inglés en los textos que genera Noteka, incluidos validaciones, errores recuperables, etiquetas de accesibilidad y controles.
- Mantener los títulos, documentos, nombres importados, IDs y códigos de error que pertenecen a datos o protocolos.

## Capabilities

### New Capabilities

Ninguna.

### Modified Capabilities

- `desktop-shell`: idioma del texto propio, incluso cuando procede de Rust.

## Impact

Interfaz, mensajes del núcleo y adaptadores locales que devuelven texto al usuario. El cambio no requiere traducir contenido del workspace.
