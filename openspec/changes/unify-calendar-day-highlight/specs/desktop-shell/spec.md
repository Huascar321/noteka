## ADDED Requirements

### Requirement: Día resaltado en campos de fecha

Los campos de fecha editables del escritorio SHALL compartir un selector de fechas que muestre en blanco el número del día seleccionado y del día con foco visible. El fondo SHALL usar un tinte legible con blanco en ambos temas y el foco de teclado SHALL subrayar el número.

#### Scenario: Navegar entre fechas

- **WHEN** una fecha está seleccionada y el usuario mueve el foco a otra fecha con el teclado
- **THEN** ambos números se leen en blanco, el día enfocado se subraya y la fecha guardada sólo cambia al confirmar la edición

#### Scenario: Editar fechas en los detalles

- **WHEN** se abre un campo de fecha de Task, Project, Goal, Milestone o Person
- **THEN** el calendario usa la fecha civil guardada y Today usa la zona horaria del workspace

#### Scenario: Escribir una fecha

- **WHEN** se ingresa una fecha válida en un campo que admite entrada directa
- **THEN** Apply actualiza el borrador con la fecha civil y Save la guarda
