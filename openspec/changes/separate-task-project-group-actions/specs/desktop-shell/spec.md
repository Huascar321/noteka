## ADDED Requirements

### Requirement: Acciones independientes en los grupos de tareas por proyecto

Las vistas agrupadas de Tasks y Home SHALL presentar una flecha izquierda visible con estado expandido accesible y un control independiente en el nombre del proyecto. La flecha MUST mostrar u ocultar las tareas del grupo. El nombre MUST abrir el proyecto original mediante la navegación existente.

#### Scenario: Plegar y abrir un proyecto
- **WHEN** se activa la flecha o el nombre de un proyecto con puntero o teclado
- **THEN** la flecha alterna sólo la visibilidad de ese grupo y el nombre navega al original sin cambiar el estado del grupo

#### Scenario: Ancho estrecho y grupos sin proyecto
- **WHEN** la vista se estrecha o muestra un grupo sin proyecto asociado
- **THEN** las acciones permanecen visibles y navegables y el grupo sin proyecto ofrece una acción de plegado
