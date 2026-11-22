## Why

La etiqueta de título que sigue al puntero en Projects Board pierde el contexto visual de la tarjeta. Al soltarla, los avisos rutinarios de guardado desplazan el tablero.

## What Changes

- Mostrar la tarjeta de proyecto completa durante el arrastre, con una animación breve al levantarla.
- Retirar los dos mensajes de guardado y mantener la indicación de destino y los errores.

## Capabilities

### New Capabilities

Ninguna.

### Modified Capabilities

- `desktop-shell`: gesto de puntero y estado de guardado de Projects Board.

## Impact

La sección de Projects compartida por Home y Projects presenta los cambios. El orden persistente sigue a cargo de las operaciones existentes.
