## Context

Home y Projects comparten la tarjeta y la sección del tablero. El gesto de puntero existente detecta la columna bajo las coordenadas del viewport.

## Goals / Non-Goals

La vista previa debe conservar el contenido, el ancho y el punto de agarre de la tarjeta. El alcance se limita al tablero de proyectos.

## Decisions

Reutilizar el componente de tarjeta y mostrarlo temporalmente en una capa inerte. Separar el desplazamiento del puntero de la animación de elevación. Usar el mismo tablero y la operación de movimiento actual con validación de revisión y persistencia en SQLite. El botón Move mantiene la alternativa de teclado.

## Risks / Trade-offs

Si la vista previa recibe el puntero o queda dentro de un contenedor recortado se pierde el destino. Verificar el gesto en WebKit y Chromium, incluidos movimiento reducido y cancelación. No se requiere migración.
