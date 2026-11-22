## Context

Home y Notes comparten el selector de `HomeNoteSection`. Cada instancia inicia en `notes_general` y selecciona vistas en memoria.

## Goals / Non-Goals

Concentrar la clasificación de notas por proyecto en Inbox. Las vistas por tipo, favoritos y All siguen disponibles.

## Decisions

Retirar la entrada del selector compartido. Mantener `notes_inbox` como fuente de resultados y la semántica de `notes_unclassified` para clientes que solicitan explícitamente el filtro anterior. Convertir esa consulta en alias de Inbox ampliaría los resultados de clientes existentes. La presentación reutiliza el selector y su navegación por teclado. No requiere migración ni lecturas adicionales.

## Risks / Trade-offs

Quien usaba la pestaña para buscar notas sin etiquetas o personas pierde ese acceso gráfico. La prueba cubre Home y la página Notes sobre la misma base sintética.
