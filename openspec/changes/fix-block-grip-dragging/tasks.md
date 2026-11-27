# Tasks

## 1. Arrastre de bloques

- [x] 1.1 Capturar el puntero en los seis puntos y resolver el destino también en el margen del panel.
- [x] 1.2 Verificar la marca de inserción, el orden, la cancelación, el menú, undo/redo y guardado en Tasks y Notes.

## Verification

- Se reprodujo el fallo al arrastrar en vertical por el margen en Chromium y WebKit. Ambos motores verificaron el arrastre corregido y ejecutaron las 27 comprobaciones del editor de Tasks y Notes. Capturas y trazas en `output/playwright/block-grip-drag/`.
