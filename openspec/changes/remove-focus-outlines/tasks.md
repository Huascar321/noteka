# Tasks

## 1. Foco del escritorio

- [x] 1.1 Retirar contornos de foco y de bloque y aplicar el indicador de teclado compartido.
- [x] 1.2 Verificar selección de bloque, formularios, diálogos y calendario en ambos temas y motores.
- [x] 1.3 Retirar también el fondo de selección de bloque y cualquier contorno de lista heredado del editor.
- [x] 1.4 Retirar la línea inferior del editor compartido y verificar la escritura en Tasks y Notes.
- [x] 1.5 Retirar la línea inferior del título y verificar la escritura en Tasks y Notes.

## Verification

- Pasaron 21 comprobaciones de foco y las comprobaciones de los 12 campos de fecha en Chromium y WebKit. Capturas comparables de la inserción y selección del bloque en `output/playwright/quiet-focus/`.
- Ambos motores confirmaron que insertar Sub-Tasks o abrir su menú de seis puntos no modifica fondo, sombra ni borde del bloque.
- Se reprodujo la línea al escribir en Tasks y Notes. Chromium y WebKit confirmaron que ambos editores conservan el cursor sin la línea. Capturas y trazas en `output/playwright/editor-focus-line/`.
- Se reprodujo la línea en ambos títulos y se verificó la escritura con cursor y sin línea en Chromium y WebKit. Pasaron 29 comprobaciones del editor y 21 de foco por motor. Capturas y trazas en `output/playwright/title-focus-line/`.
