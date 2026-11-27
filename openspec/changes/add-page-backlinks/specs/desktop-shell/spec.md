## ADDED Requirements

### Requirement: Abrir páginas que mencionan el detalle actual

El detalle de una Note o Task SHALL mostrar un contador de backlinks si tiene menciones entrantes. El contador SHALL abrir un popup navegable con los orígenes.

#### Scenario: Consultar y seguir un backlink

- **WHEN** el usuario abre el contador y selecciona una fila
- **THEN** el popup muestra el título y tipo de la página de origen, y la selección abre su detalle mediante la navegación normal
