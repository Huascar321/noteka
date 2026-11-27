# Proposal

## Why

URL de Notes sólo muestra el valor del export. Los bloques de código admiten un atributo de lenguaje, pero carecen de selector y resaltado visible.

## What Changes

- Agregar un URL editable a Notes con fallback al valor histórico del export.
- Seleccionar el lenguaje de Code y aplicar resaltado. Agregar detección local opcional en Preferences.

## Capabilities

### Modified Capabilities

- `desktop-shell`
- `block-editor`

## Impact

Campo validado en Rust, configuración local y extensión de presentación del editor. El documento conserva su formato.
