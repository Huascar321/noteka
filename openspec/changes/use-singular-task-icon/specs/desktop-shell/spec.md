## ADDED Requirements

### Requirement: Identidad visual singular de Task

La interfaz SHALL usar una hoja rellena con un solo renglón para el icono predeterminado de Task y para los accesos que identifican Tasks. La figura SHALL ser la misma durante Jelly. Checklist SHALL conservar su figura de lista con checks y las tareas con icono personalizado MUST conservar su elección.

#### Scenario: Navegar y reconocer una Task

- **WHEN** el usuario abre Tasks o encuentra una tarea con su icono predeterminado en búsqueda, breadcrumb, detalle o un tablero
- **THEN** se muestra la hoja rellena con una esquina doblada y un solo renglón, incluso durante la animación del acceso lateral
