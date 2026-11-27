## ADDED Requirements

### Requirement: Reordenar desde el margen del editor

El control de seis puntos del editor de Tasks y Notes SHALL permitir arrastrar bloques dentro de su panel, incluido el margen lateral. El editor MUST mostrar el destino durante el gesto y conservar el ID, contenido e historial al aplicar el movimiento.

#### Scenario: Arrastrar un bloque por el margen

- **WHEN** se arrastra un bloque desde los seis puntos hacia otra posición del mismo panel
- **THEN** una línea marca el destino y al soltar se reordena el bloque completo

#### Scenario: Cancelar o abrir el menú

- **WHEN** se pulsa Escape o se suelta fuera del panel durante el arrastre
- **THEN** desaparece la marca y el editor conserva el orden. Un clic en los seis puntos abre las acciones del bloque
