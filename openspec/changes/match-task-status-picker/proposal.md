# Proposal

## Why

Status en el detalle de una tarea abre un selector del sistema. El usuario pide que su menú use el mismo acabado visual que Project y Due.

## What Changes

- Mostrar To Do, Doing y Done en un menú flotante de Noteka con el material de los selectores vecinos.
- Mantener la edición del borrador y el guardado explícito del estado.

## Capabilities

### New Capabilities

Ninguna.

### Modified Capabilities

- `desktop-shell` para el selector de estado del detalle de Task.

## Impact

Detalle de Task en Svelte, design system y pruebas existentes de interfaz. El contrato de datos y las operaciones de guardado conservan su forma.
