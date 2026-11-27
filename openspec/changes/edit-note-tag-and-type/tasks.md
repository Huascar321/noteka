# Tasks

## 1. Propiedades de Notes

- [x] 1.1 Permitir elegir etiquetas en notas nuevas y guardarlas de forma atómica.
- [x] 1.2 Compartir el menú de propiedades para Type y verificar los flujos en la interfaz.
- [x] 1.3 Mostrar un icono en cada opción de Type y verificar alineación y navegación.

## Verification

- Chromium y WebKit confirmaron 17 comprobaciones por motor, incluyendo etiquetas antes de guardar, +N, captura desde Tag, edición en notas guardadas y navegación de Type. Capturas y trazas en `output/playwright/note-tag-type/`.
- Pasaron el build, 13 comprobaciones de núcleo local y 27 de lotes. Las pruebas de relaciones, vistas de Notes, paginación de Tasks y Project en borradores también pasaron.
- Chromium y WebKit verificaron los 16 iconos, la alineación, el indicador de selección y la navegación con teclado. Capturas y trazas en `output/playwright/note-type-icons/`.
