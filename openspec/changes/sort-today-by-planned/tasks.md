# Tasks

## 1. Today

- [x] 1.1 Ordenar por Planned y Priority en Rust antes de paginar y probar selección, empates y paginación.
- [x] 1.2 Mostrar Planned y Due en Today de Tasks y Home y quitar My Day de la navegación.
- [x] 1.3 Unificar los controles de Priority y Planned con Status y Due.
- [x] 1.4 Mostrar la llama de High y actualizar Today cuando se guarden las fechas o la prioridad.
- [x] 1.5 Mover las propiedades al bloque principal de Task y la revisión a Page info.
- [x] 1.6 Verificar orden, guardado, indicador, metadatos y teclado en navegador con capturas normal y angosta.
- [x] 1.7 Colocar la llama rojiza después del título y verificar la alineación, el truncado, ambos temas y el ajuste del texto en ventanas angostas.
- [x] 1.8 Aplicar el orden de Today y las columnas de estado y fechas a Inbox, Scheduled, No Due y All Active Projects.
- [x] 1.9 Alinear estado y fechas aunque varíe el ancho de las referencias a proyectos.

## Verification

- Build aprobado con cero diagnósticos de Svelte. Pasaron 16 pruebas de Home en Rust, 58 comprobaciones de Due y 14 de paginación y actualización de Tasks.
- Chromium y WebKit aprobaron 31 comprobaciones cada uno con una base SQLite sintética. Capturas de antes y después y trazas en `output/playwright/today-planned/`. La verificación no usó la ventana nativa.
- El recorrido general de navegación reproduce el mismo timeout antes de la primera comprobación en la versión previa del frontend. La comprobación de rutas de la suite de búsqueda pasó. La suite completa de búsqueda conserva una aserción de portada obsoleta sobre el mensaje en español.
- El ajuste de la llama pasó el build, 15 comprobaciones de paginación y 12 comprobaciones de interfaz por motor en Chromium y WebKit. Las capturas de antes y después y las trazas quedaron en `output/playwright/today-flame-alignment/`.
- Chromium y WebKit verificaron orden, estado, fechas, llama y ancho angosto en las vistas de tareas pendientes. Capturas y trazas en `output/playwright/task-view-columns/`.
- Ambos motores comprobaron que Today y Scheduled comparten las posiciones de estado y fechas, con referencias largas y en ancho reducido. Capturas comparables y trazas en `output/playwright/task-column-alignment/`.
