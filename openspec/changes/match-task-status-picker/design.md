# Design

## Decisions

- Usar un botón con la cápsula semántica existente y un menú de opciones mutuamente excluyentes. La superficie reutiliza `.glass-menu` y la animación anclada que usa Project. Anclar debajo del botón y abrir arriba cuando el espacio lo requiera.
- Representar la selección con `menuitemradio`, una marca visible y foco inicial en la opción actual. Los registros con estado desconocido conservan su representación hasta que se elija un estado válido.
- Enviar el valor elegido a la misma edición del borrador. El flujo existente de guardado conserva la validación, la gestión de revisiones y la persistencia.

## Scope

Aplica al detalle de Task. Los selectores del tablero y de otros tipos de entidad quedan fuera de este cambio de alcance.
