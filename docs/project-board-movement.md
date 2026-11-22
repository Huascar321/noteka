# Mover proyectos en Board

Board permite arrastrar una tarjeta antes de otra o al final de una columna.
Moverla a otra columna actualiza su estado. El botón **Mover proyecto**, visible
al pasar el puntero o enfocar la tarjeta, ofrece la misma elección con teclado:
estado y posición. Escape/Cancelar cierra el diálogo sin guardar.

Durante el arrastre, la tarjeta completa sigue al puntero desde el punto de agarre.
Una transición breve de opacidad, escala y rotación da la sensación de levantarla.
Con movimiento reducido aparece de inmediato. La tarjeta original reserva su lugar,
la columna de destino se resalta y una línea indica la inserción delante de otra tarjeta. Escape o soltar fuera
del tablero cancela el gesto. Puede iniciarse desde toda la tarjeta, incluso sus
relaciones; un clic sin arrastrar abre el elemento correspondiente. La validación del arrastre físico nativo sigue
pendiente, según la evidencia enlazada abajo.

El orden se guarda en `board_order`; los estados se validan en Rust. El adaptador
conserva el payload completo y actualiza únicamente orden/estado mediante
`changes.preview` y `changes.apply`, con revisiones esperadas, receipt y lote
atómico. No modifica documentos ni relaciones. Después se releen las secciones
Home. Durante el guardado, el tablero indica que está ocupado mediante `aria-busy`.
La columna y el orden muestran el resultado. Un conflicto informa el error y
actualiza la lectura sin reintentar escrituras.

El movimiento exige Board completo, hasta cien proyectos y metadatos disponibles.
Si la vista está paginada o contiene metadatos no interpretables, informa el límite
y deshabilita el movimiento. Active y Planned conservan sus consultas. El orden
del origen importado es un snapshot; los movimientos posteriores son locales.

[ADR0040](decisions/0040-atomic-project-board-movement.md) y
[alcance de revisión](verification-project-board-movement.md). El ajuste de
Tauri del 28/10/2026 está descrito en [verificación nativa](verification-native-project-dragging.md),
con el drop físico completo todavía pendiente de confirmar.
