## 1. Projects Board

- [x] 1.1 Reemplazar la etiqueta por la tarjeta flotante, animar su elevación y respetar movimiento reducido.
- [x] 1.2 Retirar los dos avisos y preservar el estado ocupado, los errores y el movimiento de teclado.

## 2. Verificación

- [x] 2.1 Probar el arrastre, la cancelación y el guardado en un workspace sintético, registrar capturas y actualizar las referencias de producto.

## Verification

- El build de la aplicación pasó con cero errores y avisos de Svelte.
- Chromium y WebKit pasaron los siete controles de tablero en workspaces sintéticos. Las comprobaciones específicas del arrastre verificaron el ancho, el punto de agarre, el contenido, el destino bajo el puntero y el estado persistido en SQLite.
- En WebKit se comprobaron además el ancho estrecho en tema oscuro, el aviso de conflicto y el guardado mediante el diálogo de teclado. Movimiento reducido permite el seguimiento sin la animación de elevación.
- Capturas del antes y el después, video del gesto y trazas en `output/playwright/project-card-lift/`. Se usó la UI compilada con el núcleo local a través del puente de pruebas. La verificación física sobre una ventana Tauri sigue registrada en el cambio previo.
