# Design

## Decisions

- Today sigue leyendo `tasks_projects_in_progress`. Se compara Planned ascendente antes de la paginación. Las tareas sin Planned quedan al final. Dentro de una fecha y entre las no planificadas se usa Priority (High, Normal, Low), con prioridad ausente tratada como Normal. El desempate final conserva el orden por creación descendente e ID.
- Tasks y Home comparten la fila de Today. Planned y Due tienen etiquetas visibles y usan la fecha civil local guardada. En ventanas angostas se muestran debajo del título.
- Las tareas High muestran una llama de rojo cálido después del título y una descripción accesible. La llama usa un rojo más claro en tema oscuro. El título usa el espacio disponible antes del icono y puede truncarse o envolver según el ancho. Al guardar Planned, Due o Priority, se renueva el lector de Today que está abierto sin mover el foco del detalle.
- Eliminar My Day de las secciones y sus acciones de captura en escritorio. La consulta local `workflow.query` y los datos siguen disponibles.
- Status y Priority usan el mismo menú con selección por teclado. Due y Planned usan el mismo campo de fecha y el mismo calendario, con iconos y nombres accesibles propios. El borrador y el guardado usan los campos existentes.
- Priority y Planned comparten la cuadrícula principal de las tareas. Page info reutiliza el panel anclado al menú de la página y conserva el texto de revisión. El icono de High en el menú y las filas de Today es un único componente.
