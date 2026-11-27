# Página Tasks

El breadcrumb compartido muestra Home → Tasks y mantiene Home navegable.
Tasks del menú lateral abre una página amplia con icono sobre el título,
tabs de vistas (Inbox/Today/Week/Month…), el botón New y las vistas locales de Home.
Today es la vista inicial y agrupa las tareas pendientes de proyectos
Doing/Ongoing no archivados. Cada grupo muestra primero las tareas con Planned
en orden cronológico y deja las tareas sin Planned al final. Entre tareas con la
misma fecha o sin Planned, Priority ordena de High a Normal a Low. Una llama
al final del título indica High priority. Planned y Due
aparecen con etiquetas distintas en las filas de Tasks y Home. Inbox, Scheduled,
No Due y All Active Projects usan el mismo orden y muestran el estado y la llama de High.
No Due muestra Planned como única fecha. All Active Projects agrega los proyectos con estado Planned. La vista core `tasks_today`
conserva su filtro por vencimiento para CLI/MCP. My Day se retiró de la
navegación de escritorio. Today e Inbox
acumulan páginas de diez tareas con Load more; Scheduled, No Due y All usan
páginas de catorce. Week y Month cargan hasta cien tareas por período, no
ofrecen Load more ni un listado aparte de tareas sin fecha. Cambiar vista o
actualizar reinicia la página, sin duplicar IDs. Inbox no agrega un aviso
explicativo adicional. Apertura y
captura pasan por las guardias de buffers existentes y crear no asigna fechas.
Las filas con metadatos detallados mantienen las columnas de estado, Planned y Due
alineadas aunque el nombre del proyecto tenga distinto largo. En ancho reducido,
los metadatos pasan debajo del título.
El checkbox de To Do es un cuadrado vacío con borde neutro. Doing muestra un
guion blanco y Done un check blanco, ambos sobre el mismo color primario. Se comparte
con Home y las listas de Project y Sub-Tasks.

Recurring y Active Content se listan deshabilitadas en More views; no ocupan
la tira de tabs. La tira envuelve en varias filas cuando no entra, sin scroll
horizontal ni vistas ocultas. No hay acciones ficticias de colaboración,
backlinks o portada de Notion.

## Projects

El nombre de un proyecto relacionado abre su detalle desde la fila o el
encabezado de grupo en Tasks. El listado general, Board y Deadlines se consultan
desde la página maestra Projects en el menú lateral.

## Lectura y teclado

La lista de Tasks mantiene estado, error/reintento, vista y cursor propios. Las
respuestas de consultas abandonadas se descartan.
⌘R en macOS, Ctrl+R en Windows/Linux o F5 refrescan la página Tasks activa sin
recargar el WebView; diálogos y bloqueos impiden ejecutar el refresco. Se conserva
la vista elegida. Ambos temas y la ventana estrecha mantienen controles alcanzables.

Home conserva sus vistas iniciales anteriores. Este ajuste no modifica el detalle
individual de una tarea: las capturas suministradas muestran la página Tasks.


Los selectores existentes de regreso a Home en los recorridos históricos se
adaptaron al breadcrumb, sin agregar escenarios ni ejecutar esos recorridos.


## Pies y acciones de fila

Las cinco secciones omiten los contadores y fechas de consulta de sus pies;
la cobertura queda en Opciones de vista. El aviso técnico final de Home se retiró.
Load more aparece sólo cuando hay otra página y acumula IDs únicos. Todo el ancho
de esa fila activa el mismo botón. También ocupan todo su contenedor las filas
New page/New task sin borde; las capturas y tarjetas con borde conservan su estilo.
No se guarda un borrador al crearlo. Load more en Home abre la página maestra
de la sección con la vista elegida.


## Contenido del detalle

Abrir una Task muestra su cuerpo bajo Status, Project, Due, Priority y Planned.
Enter desde el título permite comenzar, `/` agrega bloques y Guardar/⌘/Ctrl+S
confirma. Page info en el menú de tres puntos muestra los metadatos de la tarea. Las Tasks sin cuerpo
siguen sin documento persistido hasta editarlo y guardarlo.
[Uso, compatibilidad y límites](task-page-content.md).
