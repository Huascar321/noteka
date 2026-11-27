## ADDED Requirements

### Requirement: Normalización verificable de Notes importadas

La normalización SHALL requerir la identidad del workspace, la revisión y los bloques originales acreditados. MUST conservar el contenido restante, vínculos, fechas y procedencia, guardar la URL válida que aún se lee del export y dejar la información histórica recuperable.

#### Scenario: Plan acreditado con respaldo

- **WHEN** se aplica el plan sobre las revisiones previstas y existe un respaldo restaurable
- **THEN** la operación conserva los IDs de notas y bloques restantes, registra nuevas revisiones sin alterar las fechas de modificación y actualiza la búsqueda local

#### Scenario: Edición concurrente o prefijo distinto

- **WHEN** una de las revisiones o bloques del plan cambió
- **THEN** se revierte todo el lote y se conserva el documento vigente
