# Proposal

## Why

Al abrir una página mencionada, el usuario necesita encontrar las notas y tareas que la referencian.

## What Changes

- Mostrar un contador de backlinks en el detalle de la página mencionada y abrir una lista navegable de orígenes.
- Admitir Notes y Tasks como orígenes y destinos del selector `@`.

## Capabilities

### Modified Capabilities

- `block-editor` admite destinos de Task y consultas inversas de menciones guardadas.
- `desktop-shell` presenta el contador y el popup de backlinks.

## Impact

Editor, consulta local de documentos y detalle de Notes y Tasks. Se reutilizan los enlaces existentes.
