# Proposal

## Why

Las relaciones y otras propiedades con varios valores pueden ocupar muchas filas en los detalles de las páginas. El usuario pide extender el patrón compacto a esas propiedades y retirar la frase de ayuda del editor vacío.

## What Changes

- Mostrar hasta dos vínculos por grupo y un botón +N con la cantidad restante.
- Abrir desde +N un panel flotante buscable con acceso a las páginas y una acción por vínculo para desvincularlo.
- Mantener a mano las acciones para agregar y quitar relaciones.
- Mostrar las opciones iniciales de Note y Task sin el texto sobre Enter.

## Capabilities

### New Capabilities

Ninguna.

### Modified Capabilities

- `desktop-shell` para las propiedades multivalor y las opciones iniciales del editor de Note y Task.

## Impact

Detalle de página, selector de relaciones y design system. Las operaciones y la persistencia se reutilizan.
