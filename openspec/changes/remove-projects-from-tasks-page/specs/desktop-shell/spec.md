## MODIFIED Requirements

### Requirement: Página Tasks del menú lateral

Tasks SHALL abrir una página amplia con icono sobre título, navegación Inbox/Today/Week/Month, New Task y filas compactas con relaciones/fechas locales. Inbox MUST listar tareas pendientes sin relación Project local. MUST iniciar Today, acumular páginas únicas y mantener apertura/captura protegidas. MUST NOT ofrecer la vista Unclassified ni un control manual de Inbox. Recurring y Active Content se identifican como pendientes deshabilitadas en More views; la tira de vistas envuelve sin ocultar vistas ni usar scroll horizontal.

#### Scenario: Apertura y páginas independientes

- **WHEN** se navega a Tasks, se cambia de vista o se solicita Load more
- **THEN** aparece Today inicialmente, cada vista conserva su identidad de consulta y las páginas siguientes acumulan tareas únicas; una respuesta vieja no reaparece tras cambiar vista o abandonar la página

#### Scenario: Proyectos relacionados

- **WHEN** una fila o grupo de tareas muestra el nombre de un proyecto relacionado
- **THEN** al activarlo se abre el proyecto original y la página Tasks presenta únicamente sus vistas de tareas

#### Scenario: Error y captura

- **WHEN** falla la lectura o se abre un original o New Task
- **THEN** el error permite reintentar sin fingir ausencia, y apertura/captura usan guardias y originales existentes; crear no asigna fechas ni guarda automáticamente

## REMOVED Requirements

### Requirement: Projects integrado en la página Tasks

**Reason**: La página maestra de Projects ya ofrece sus vistas y calendario.

**Migration**: Usar el acceso Projects del menú lateral o abrir el proyecto desde la fila o grupo de tareas.
