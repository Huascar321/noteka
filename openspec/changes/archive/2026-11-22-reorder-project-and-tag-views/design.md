## Context

Cada sección genera sus pestañas y el menú Nav a partir de una lista compartida.

## Goals / Non-Goals

Cambiar el orden de presentación. La vista elegida al entrar depende del lector de cada pantalla.

## Decisions

Reordenar las listas de Projects y Tags en los componentes existentes. El orden del DOM sirve también al teclado. Home puede usar la primera vista declarada para iniciar su lectura.

## Risks / Trade-offs

Verificar los dos menús y las secciones integradas para detectar discrepancias.
