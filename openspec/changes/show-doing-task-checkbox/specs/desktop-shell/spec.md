## ADDED Requirements

### Requirement: Indicar Doing en el checkbox de tarea

Los checkboxes de tareas del escritorio SHALL mostrar Doing con un guion blanco centrado sobre el color primario y exponer el estado mixto. Done SHALL usar el mismo fondo con un check blanco. To Do MUST conservar el cuadrado vacío y los tres estados MUST conservar su comportamiento de activación.

#### Scenario: Reconocer y completar una tarea Doing

- **WHEN** se muestra una tarea Doing en una lista con checkbox
- **THEN** su checkbox se distingue de To Do y Done y al activarlo se guarda Done

#### Scenario: Comparar Doing y Done

- **WHEN** se muestran checkboxes de Doing y Done en Tasks u otra lista de tareas
- **THEN** ambos tienen el mismo fondo primario. Doing muestra un guion y Done un check
