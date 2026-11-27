## ADDED Requirements

### Requirement: Menú visual de estado del detalle de Task

El campo Status de Task SHALL mostrar To Do, Doing y Done en un menú anclado con el material flotante compartido por Project y Due. SHALL indicar el estado actual mediante texto y una marca de selección, conservar el foco y las alternativas visuales del sistema, y actualizar el borrador mediante el flujo de guardado explícito existente.

#### Scenario: Selección de estado con puntero o teclado
- **WHEN** se abre Status y se elige otro estado con puntero o teclado
- **THEN** se actualiza la cápsula con el valor elegido, el foco vuelve al disparador y la persistencia espera Save

#### Scenario: Cierre sin cambio
- **WHEN** se cierra Status con Escape, clic exterior o una segunda activación del disparador
- **THEN** se conserva el estado anterior y Escape devuelve el foco al disparador sin cerrar el detalle

#### Scenario: Tema y espacio disponible
- **WHEN** se abre Status en tema claro u oscuro, cerca de un borde o con preferencias de accesibilidad
- **THEN** el menú permanece en el viewport y usa el material y las alternativas compartidas de los popovers
