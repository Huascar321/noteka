# Design

## Decisions

- Una subtarea es una Task. Guarda el ID de su padre en `parent_task_id`. Rust valida que el padre sea una tarea activa al asignarlo y rechaza ciclos dentro de la misma transacción. El vínculo se guarda con la creación del registro.
- La estructura agrega un bloque de documento `subtasks`. Delete en el menú de seis puntos elimina el bloque del borrador y conserva las subtareas vinculadas. La lista pagina con `entity.list`. Cada subtarea se abre y se edita como la misma Task, con una acción para volver a su padre.
- Los tres Boards usan el mismo componente de arrastre y diálogo Move. El Board de tareas ordena por `board_order` cuando hay posiciones guardadas y conserva el orden por vencimiento y título para las demás. Los movimientos guardan estado y posición atómicamente usando cambios con CAS. Cuando falta cargar parte del tablero se conserva la lectura y se ofrece cargar más.
- La tarjeta de Task se arrastra desde toda su superficie. El diálogo Move se abre con clic secundario o con Shift+F10 desde la tarjeta enfocada.
- La representación sigue siendo JSON en las entidades. No requiere migración SQLite.
