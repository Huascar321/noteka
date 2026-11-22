## Why

Inbox y Unclassified se superponen y obligan a elegir entre dos vistas para organizar notas. El usuario pidió la misma simplificación visual que en Tasks.

## What Changes

- Retirar Unclassified de Home y de la página Notes.
- Mostrar en Inbox las notas activas sin proyecto, incluso si tienen etiquetas o personas vinculadas.

## Capabilities

### New Capabilities

Ninguna.

### Modified Capabilities

- `desktop-shell`: selección de vistas de notas.

## Impact

El cambio afecta la navegación y su prueba de regresión. Los clientes de `home.query` pueden seguir consultando la clasificación histórica.
