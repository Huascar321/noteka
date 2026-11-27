# Tasks

## 1. Composición de Tasks

- [x] 1.1 Retirar el bloque Projects y su lector de Tasks.
- [x] 1.2 Verificar la apertura de proyectos desde las tareas y que Projects siga disponible en su página.

## Verification

- Chromium y WebKit confirmaron la ausencia del bloque, la apertura desde la fila Scheduled y el grupo Today, y Board en su propia página. Capturas y trazas en `output/playwright/tasks-without-projects/`.
- Pasaron el build, 21 comprobaciones de paginación de Tasks y 19 del calendario Deadlines de Projects.
