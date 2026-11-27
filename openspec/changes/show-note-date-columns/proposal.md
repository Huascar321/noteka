# Proposal

## Why

La antigüedad en días dificulta identificar cuándo se creó o editó una nota. Las fechas tienen que quedar alineadas al recorrer la lista.

## What Changes

- Reemplazar la antigüedad de Notes por Created y Modified, usando las fechas de origen cuando estén disponibles.
- Compartir la presentación de fechas etiquetadas con Tasks → Scheduled.

## Capabilities

### Modified Capabilities

- `desktop-shell` para las filas de Notes.

## Impact

Proyección de metadatos de Home, contrato generado y filas de Notes. No requiere migración de SQLite.
