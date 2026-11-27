# Design

El control lateral captura el puntero desde la pulsación principal. A partir de seis píxeles de desplazamiento, el gesto muestra la posición de inserción. La coordenada vertical se mantiene y la horizontal se proyecta sobre el editor para resolver el bloque de destino. Soltar aplica una única transacción de movimiento de ProseMirror sobre el nodo existente.

Escape, cancelación del puntero, pérdida de foco y soltar fuera del panel limpian el gesto. El clic y las acciones de teclado siguen abriendo el menú. El documento conserva sus IDs, historial y guardado explícito. El cambio se limita a la interfaz.
