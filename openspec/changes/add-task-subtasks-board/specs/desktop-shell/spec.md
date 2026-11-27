## ADDED Requirements

### Requirement: Estructura de subtareas en el detalle de Task

Una Task SHALL ofrecer Task with Sub-Tasks como única opción de estructura al empezar el cuerpo y una acción para agregar el bloque desde el menú de página. La escritura directa y el menú de bloques SHALL seguir disponibles. Al guardar, el bloque SHALL mostrar únicamente subtareas originales del padre y ofrecer List, Board, Calendar y New task. Rust MUST rechazar padres de otro tipo, asignaciones a padres archivados y ciclos.

#### Scenario: Empezar el cuerpo de una tarea

- **WHEN** se abre una tarea con un cuerpo vacío
- **THEN** Task with Sub-Tasks es la única opción de estructura y el usuario puede escribir directamente en el cuerpo

#### Scenario: Insertar Sub-Tasks al principio

- **WHEN** se crea Sub-Tasks desde el cuerpo vacío o desde Add Sub-Tasks
- **THEN** el bloque ocupa la primera posición, reemplaza el párrafo vacío inicial si era el único bloque y conserva el contenido previo debajo

#### Scenario: Crear una subtarea

- **WHEN** se crea una tarea desde una columna de un bloque de subtareas guardado
- **THEN** el borrador toma el padre y el estado de la columna, y Save crea una única Task vinculada

#### Scenario: Intentar crear antes de guardar el padre

- **WHEN** se pasa el puntero sobre un botón de creación en Sub-Tasks con cambios del padre pendientes de guardar
- **THEN** se muestra “Save the parent task before creating subtasks.” y la acción permanece deshabilitada hasta guardar

#### Scenario: Quitar el bloque de subtareas

- **WHEN** el usuario elige Delete en el menú de seis puntos a la izquierda del bloque y guarda la tarea
- **THEN** el bloque deja de aparecer y las subtareas conservan su padre y se muestran al agregar el bloque de nuevo

### Requirement: Arrastre compartido en tableros

Los Boards de Projects, detalle de proyecto y subtareas SHALL usar la misma presentación de tarjeta completa, animación de arrastre, indicador de destino y diálogo Move accesible. El movimiento de tareas entre columnas o posiciones SHALL guardar estado y orden de forma atómica.

#### Scenario: Arrastrar o mover una tarjeta

- **WHEN** se coloca una tarjeta antes de otra o al final de una columna en un tablero completo
- **THEN** el tablero guarda la posición y el estado y los conserva al volver a abrirlo

#### Scenario: Operar una tarjeta de Task

- **WHEN** se interactúa con una tarjeta de Task en el detalle de Project o en Sub-Tasks
- **THEN** la tarjeta admite arrastre desde cualquier punto. En el detalle de Project se abre Move con clic secundario o Shift+F10. En Sub-Tasks se abre Move con Alt+Enter

#### Scenario: Eliminar desde una tarjeta de Sub-Tasks

- **WHEN** se hace clic secundario o se presiona Shift+F10 sobre una tarjeta de Sub-Tasks
- **THEN** se abre un menú con una única acción Delete. Al elegirla la tarea se archiva con el control de revisión existente y se retira del tablero activo

## MODIFIED Requirements

### Requirement: Detalle de Task con propiedades y cuerpo editable

El escritorio SHALL mostrar título, Status, Project, Due, Priority y Planned, relaciones y cuerpo enriquecido. MUST conservar breadcrumb, icono, temas, ancho estrecho, guardias de navegación y acciones disponibles. Page info SHALL mostrar los metadatos de tareas guardadas. El detalle MUST ofrecer las subtareas locales y MUST NOT presentar acciones sin soporte local para comentarios, recurrencia o seguimiento de tiempo.

#### Scenario: Composición de la tarea original

- **WHEN** se abre una Task desde Home, Tasks o búsqueda
- **THEN** su detalle muestra las propiedades principales y el cuerpo de la misma tarea, y el proyecto abre su original mediante las guardias

#### Scenario: Formato no reconocido y ventana estrecha

- **WHEN** una Task tiene un cuerpo desconocido o se reduce el ancho en cualquier tema
- **THEN** el original desconocido se ofrece como JSON recuperable sin editor que lo reemplace; con cuerpo compatible, título, propiedades y editor permanecen alcanzables sin overflow global
