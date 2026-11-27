## ADDED Requirements

### Requirement: Orden de tareas en Today

La vista Today de Tasks y Home SHALL conservar los grupos Doing/Ongoing y su selección de tareas pendientes. El núcleo SHALL ordenar dentro de cada grupo por Planned ascendente antes de paginar, con fechas ausentes al final. Para tareas con la misma fecha o sin Planned MUST ordenar por Priority (High, Normal, Low) y aplicar el orden previo si la prioridad también coincide.

#### Scenario: Tareas con fechas diferentes o ausentes

- **WHEN** se abre Today con un proyecto elegible que contiene tareas pendientes con y sin Planned
- **THEN** las tareas planificadas aparecen primero en orden cronológico, las restantes al final y el orden se conserva al cargar la página siguiente

### Requirement: Fechas de planificación y vencimiento en Today

La interfaz SHALL mostrar Planned y Due con etiquetas diferentes para las fechas disponibles.

#### Scenario: Una tarea con Planned y Due

- **WHEN** Today muestra una tarea con ambas fechas
- **THEN** la fila muestra cada fecha civil con su etiqueta visible, incluso si ambas fechas coinciden

#### Scenario: Otras vistas de tareas pendientes

- **WHEN** se abre Inbox, Scheduled, No Due o All Active Projects
- **THEN** las filas conservan el criterio de orden de Today y muestran estado, Planned y la llama de High. Las vistas con vencimientos también muestran Due

#### Scenario: Filas con referencias de distinto largo

- **WHEN** Scheduled u otra vista con fechas presenta filas con referencias a proyectos de distinto largo
- **THEN** estado, Planned y Due conservan la alineación de Today. El nombre del proyecto aprovecha su propia columna y los metadatos se ajustan debajo del título en ancho reducido

### Requirement: Indicador de prioridad alta en Today

Today SHALL mostrar una llama de color rojizo después del título de las tareas High y exponer High priority como descripción accesible. La opción High del menú de Priority SHALL usar la misma llama. Los cambios de Planned, Due y Priority guardados desde el detalle SHALL actualizar Today cuando esté abierto.

#### Scenario: Alineación de títulos con prioridades distintas

- **WHEN** Today muestra tareas High y Normal con el mismo tipo de icono de tarea
- **THEN** la llama queda después del texto y el título de cada fila inicia en la misma columna

#### Scenario: Guardar un cambio de prioridad

- **WHEN** el usuario guarda una tarea con Priority High desde Today
- **THEN** aparece la llama en la fila y Today actualiza su posición según Planned y Priority

### Requirement: Selectores de Priority y Planned en el detalle de Task

Priority SHALL compartir el menú de selección y el comportamiento de teclado de Status. Planned SHALL compartir el calendario y el comportamiento de teclado de Due y usar el día civil del workspace. Los cambios SHALL pasar por el guardado de la tarea.

#### Scenario: Editar Priority y Planned

- **WHEN** el usuario selecciona una prioridad y selecciona o limpia una fecha Planned desde las propiedades principales
- **THEN** el detalle muestra los valores elegidos en el borrador y Save los confirma sin cambiar Due

## MODIFIED Requirements

### Requirement: Apertura y navegación local

La interfaz SHALL permitir seleccionar o crear un workspace. El menú lateral SHALL ofrecer en orden Home, Tasks, Notes, Projects, Tags, Goals y People, con la búsqueda separada y Collections como botón accesible. MUST conservar las otras rutas secundarias y mostrar estados vacíos y errores. MUST NOT ofrecer My Day en escritorio. La consulta My Day SHALL seguir disponible para CLI y MCP.

#### Scenario: Primer workspace

- **WHEN** se inicia la aplicación sin un workspace seleccionado
- **THEN** ofrece crear o abrir uno y muestra su ruta después de seleccionarlo

#### Scenario: Workspace no disponible

- **WHEN** la ruta seleccionada no se puede abrir
- **THEN** muestra el error y permite elegir otra ruta sin presentar datos de otro workspace como propios

#### Scenario: Navegación primaria reducida

- **WHEN** se abre un workspace y se recorre el lateral por teclado
- **THEN** aparecen los siete destinos y el botón accesible Collections, y la búsqueda conserva Archive, Inbox, Pending, Overdue, Active Projects, Areas y Resources

#### Scenario: Búsqueda de la sección retirada

- **WHEN** el usuario busca My Day en la navegación de escritorio
- **THEN** la búsqueda no ofrece una ruta My Day

### Requirement: Detalle de Task con propiedades y cuerpo editable

El escritorio SHALL mostrar título, Status, Project, Due, Priority y Planned, relaciones y cuerpo enriquecido. MUST conservar breadcrumb, icono, temas, ancho estrecho, guardias de navegación y acciones disponibles. El menú de tres puntos SHALL ofrecer Page info para tareas guardadas. El detalle MUST NOT presentar View details ni acciones sin soporte local de subtareas, Content, comentarios, recurrencia o seguimiento de tiempo.

#### Scenario: Composición de la tarea original

- **WHEN** se abre una Task desde Home, Tasks o búsqueda
- **THEN** su detalle muestra las propiedades principales y el cuerpo de la misma tarea, y el proyecto abre su original mediante las guardias

#### Scenario: Formato no reconocido y ventana estrecha

- **WHEN** una Task tiene un cuerpo desconocido o se reduce el ancho en cualquier tema
- **THEN** el original desconocido se ofrece como JSON recuperable sin editor que lo reemplace; con cuerpo compatible, título, propiedades y editor permanecen alcanzables sin overflow horizontal global

#### Scenario: Consultar la revisión

- **WHEN** el usuario selecciona Page info desde el menú de tres puntos de una tarea guardada
- **THEN** puede leer la revisión, la fecha de actualización y la zona horaria sin desplazar el contenido de la tarea
