## ADDED Requirements

### Requirement: Detalle nativo de Note con relaciones en el borrador

La Note sin propiedades de export proyectadas SHALL abrir sin View details. Relations SHALL permitir elegir proyectos y personas antes de guardar. Projects y People SHALL usar chips individuales para cualquier cantidad de vínculos.

#### Scenario: Agregar proyectos y personas antes del primer guardado

- **WHEN** se agregan vínculos desde el borrador de una Note
- **THEN** Projects muestra hasta dos chips con acción de desvincular y +N para el resto. Save MUST guardar la nota y los vínculos en la misma transacción
