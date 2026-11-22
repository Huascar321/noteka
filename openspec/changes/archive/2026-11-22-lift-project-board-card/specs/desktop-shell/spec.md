## MODIFIED Requirements

### Requirement: Movimiento de tarjetas de Projects Board

Projects Board SHALL permitir arrastrar una tarjeta antes de otra o al final de una columna, tanto dentro de su estado como entre estados. MUST ofrecer alternativa de teclado con elección de estado/posición, indicadores de destino, estado ocupado accesible y errores de guardado, sin iniciar un movimiento desde datos de arrastre externos ni impedir abrir el proyecto o sus referencias.

#### Scenario: Orden y estado
- **WHEN** se suelta un proyecto en una posición válida de Board o se confirma Mover con teclado
- **THEN** se conserva ese orden tras recargar y cambiar de columna cambia el estado; soltarlo en su misma posición no escribe datos

#### Scenario: Cancelación o página incompleta
- **WHEN** se cancela el arrastre, se cierra el diálogo o el tablero es una página parcial/no interpretable
- **THEN** no se inicia una escritura y la limitación se informa; el resto de navegación conserva sus guardias

#### Scenario: Levantar la tarjeta y seguir el puntero

- **WHEN** el usuario arrastra una tarjeta más allá del umbral del gesto
- **THEN** la tarjeta completa sigue al puntero desde su punto de agarre y deja visible el origen. La elevación aparece suavemente y es inmediata con movimiento reducido. La vista previa permite detectar las columnas y se retira al cancelar o soltar.

#### Scenario: Mover sin avisos de guardado

- **WHEN** se guarda la nueva posición
- **THEN** Board expone su estado ocupado durante la operación y refleja el resultado en la columna, omitiendo los textos de guardado en curso y de posición guardada. Un fallo muestra el error.
