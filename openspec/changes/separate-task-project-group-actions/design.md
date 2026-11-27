# Design

## Decisions

- La cabecera de los grupos de tareas usa controles hermanos. Un botón de 28 px muestra el icono de 16 px, controla la visibilidad del contenido y declara su estado mediante `aria-expanded`.
- El nombre y su icono comparten la acción de abrir por ID que antes tenía el botón al extremo derecho. Cada grupo conserva su propio estado expandido mientras la vista lo mantiene montado.
- Los grupos sin proyecto conservan una única acción de plegado. La carga, el conteo y la creación contextual siguen en el componente de Tasks.
