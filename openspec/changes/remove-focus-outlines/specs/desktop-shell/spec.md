## ADDED Requirements

### Requirement: Foco sin contorno

El escritorio SHALL omitir los contornos de foco tanto con teclado como con puntero. La navegación con teclado MUST identificar el control enfocado mediante una marca inferior legible, excepto en el título y el contenido del documento. En esas superficies, el cursor de texto SHALL indicar la posición de escritura. El editor SHALL conservar el aspecto del bloque al seleccionarlo.

#### Scenario: Insertar o seleccionar un bloque

- **WHEN** el usuario inserta Sub-Tasks o abre el menú del bloque desde los seis puntos
- **THEN** el bloque aparece sin contorno ni cambio de fondo y sus operaciones siguen disponibles

#### Scenario: Navegar con teclado

- **WHEN** el usuario navega entre controles o dentro del calendario con el teclado
- **THEN** el foco se reconoce sin ningún contorno y el día resaltado conserva el número blanco

#### Scenario: Escribir en el editor compartido

- **WHEN** el usuario escribe en el título o el contenido de una Task o una Note
- **THEN** el cursor de texto conserva su posición y no aparece una línea debajo de la superficie editable
