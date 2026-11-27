# Tasks

## 1. Fechas e iconos de sección

- [x] 1.1 Exponer la fecha original de creación y mostrar Created y Modified alineadas.
- [x] 1.2 Rellenar los iconos de las secciones y usar el icono de Notes en All.
- [x] 1.3 Verificar procedencia, alineación, diseño estrecho y movimiento con evidencia visual.
- [x] 1.4 Omitir los nombres de personas en las filas de Notes y comprobar Relations.

## Verification

- Build aprobado y 18 pruebas de Home en Rust.
- 26 comprobaciones por motor en Chromium y WebKit, con fechas locales, de origen y parciales, Home, Notes, All, temas, ancho de 420 px y Jelly. Capturas y trazas en `output/playwright/note-date-columns/`.
- Se verificó la alineación existente de Scheduled. La suite general de navegación espera cinco indicadores `.home-coverage` ausentes al arrancar, tanto antes como después de este cambio.
- Chromium y WebKit confirmaron los 5 px entre etiqueta y fecha en Notes y Scheduled. Capturas, incluida la vista estrecha, y trazas en `output/playwright/note-date-spacing/`.
- Chromium y WebKit comprobaron las filas de Home, Notes y All, y la
  conservación de los vínculos en Relations. Evidencia en
  `output/playwright/note-relation-rows/`.
