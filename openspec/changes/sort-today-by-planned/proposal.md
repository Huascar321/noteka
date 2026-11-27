# Proposal

## Why

Today agrupa las tareas pendientes por proyecto. Hace falta poder ver cuándo se planificó cada tarea y distinguir esa fecha de su vencimiento desde la misma lista.

## What Changes

- Retirar la sección My Day de la interfaz de escritorio.
- Ordenar las tareas de Today por Planned dentro de cada proyecto.
- Usar Priority para ordenar las tareas con la misma fecha o sin Planned.
- Identificar las tareas High con una llama discreta después del título para alinear el inicio de los textos.
- Mostrar Planned y Due con sus etiquetas cuando la tarea tenga esas fechas.
- Compartir el selector de Status con Priority y el calendario de Due con Planned.
- Mostrar Priority y Planned en el bloque principal de propiedades y mover la revisión a Page info.

## Capabilities

### New Capabilities

Ninguna.

### Modified Capabilities

- `desktop-shell` para la vista Today de Tasks y Home y la navegación de escritorio.

## Impact

Consulta local de Today en Rust, filas compartidas de Tasks y Home y búsqueda de secciones.
