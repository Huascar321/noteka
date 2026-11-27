# Tasks

## 1. Subtareas y tableros

- [x] 1.1 Validar, consultar y guardar la relación padre e hijo.
- [x] 1.2 Unificar presentación y arrastre de los tableros, con orden persistente.
- [x] 1.3 Agregar la estructura de subtareas con acceso a sus tareas originales.
- [x] 1.4 Quitar el bloque con Delete desde el menú de seis puntos y conservar las subtareas.
- [x] 1.5 Verificar arrastre, edición, retiro y persistencia con capturas.
- [x] 1.6 Retirar el control visible Move de las tarjetas de Task y verificar arrastre, acceso por teclado y el menú de bloques.
- [x] 1.7 Mostrar únicamente Task with Sub-Tasks como opción de estructura al empezar el cuerpo de una tarea.
- [x] 1.8 Insertar Sub-Tasks al principio en ambos accesos, reemplazando el párrafo inicial cuando esté vacío.
- [x] 1.9 Explicar el guardado requerido en los botones de creación de Sub-Tasks.
- [x] 1.10 Ofrecer Delete en el menú contextual de las tarjetas de Sub-Tasks con archivo reversible.

## Verification

- Chromium y WebKit verificaron creación, reordenamiento con puntero y teclado, ancho reducido y restauración del bloque con sus hijos. Capturas y trazas en `output/playwright/task-subtasks-board/`.
- Pasaron las pruebas Rust de Home y la regresión del tablero de Projects.
- Chromium y WebKit verificaron arrastre desde el borde de la tarjeta, Move con clic secundario y Shift+F10, y Delete en el menú de seis puntos del bloque. Capturas y trazas en `output/playwright/task-card-refinement/`.
- Chromium y WebKit verificaron la opción única en Task, las opciones propias de Note y el reordenamiento del bloque desde los seis puntos en ambas direcciones. Capturas y trazas en `output/playwright/quiet-focus/`.
- Ambos motores verificaron que los dos accesos insertan el tablero primero y que Save conserva los IDs y el orden de los bloques previos.
- Chromium y WebKit verificaron el tooltip en el encabezado, las tres columnas, List y Calendar, y la creación después de Save. Capturas y trazas en `output/playwright/subtask-save-tooltip/`.
- Chromium y WebKit verificaron el menú de una acción, el retorno de foco, Move por teclado, el archivo de una sola subtarea y su restauración. Capturas comparables y trazas en `output/playwright/subtask-card-menu/`.
