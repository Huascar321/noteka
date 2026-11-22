## 1. Implementación

- [x] 1.1 Retirar Unclassified del selector compartido y actualizar las referencias de producto y la decisión registrada.

## 2. Verificación

- [x] 2.1 Actualizar y ejecutar la regresión de Inbox con las dos superficies y los vínculos Project, Tag y People.
- [x] 2.2 Comprobar las pantallas, conservar las capturas y validar el cambio.

## Verification

La regresión `npm run test:headless-inbox` pasó sus 13 controles con CLI y SQLite en un workspace sintético. Incluye Home, la página Notes, los vínculos Tag/People, asignar un Project y quitarlo. El build pasó con cero errores y advertencias de Svelte. Se verificaron las ocho vistas en ambos selectores y la selección de Inbox en ventana estrecha. Las capturas y trazas de esta ejecución están en `output/playwright/simplify-notes-inbox/`.
