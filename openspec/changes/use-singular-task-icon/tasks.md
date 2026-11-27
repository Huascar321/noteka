# Tasks

## 1. Identidad de Task

- [x] 1.1 Actualizar el SVG local, la escena Jelly y los accesos que usan la figura de lista para representar Tasks.
- [x] 1.2 Verificar la figura en navegación, detalle y tarjetas con capturas de la interfaz.
- [x] 1.3 Sustituir la casilla por una hoja de un renglón y verificar la revisión visual, incluida la animación.

## Verification

- Chromium y WebKit verificaron navegación, búsqueda, detalle, Jelly y la conservación de Checklist y de los iconos personalizados. Capturas y trazas en `output/playwright/singular-task-icon/`.
- La captura del tablero de subtareas en `output/playwright/task-subtasks-board/` muestra el icono en las tarjetas. El build y la verificación del catálogo pasaron.
- La revisión con la hoja se verificó en ambos navegadores con capturas comparables y trazas en `output/playwright/task-card-refinement/`.
