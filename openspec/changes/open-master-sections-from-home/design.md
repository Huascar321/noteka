# Design

## Decisions

- Home conserva su consulta acotada. El botón envía a la navegación principal la sección y la vista elegida; la página maestra arranca su lector desde esa vista y usa sus propios cursores.
- Los accesos desde el menú lateral conservan los valores iniciales actuales. La navegación desde Home respeta el flujo existente de cierre de Peek y cambios pendientes.
- Reutilizar la fila Load more y su condición de disponibilidad. Las páginas maestras conservan la paginación local.
