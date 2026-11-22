## MODIFIED Requirements

### Requirement: Página Projects del menú lateral

Projects SHALL abrir una página amplia con icono propio sobre título, Nav, By Tag/By People, New Project y vistas Board/Active/Planned/Deadlines/Completed/On Hold. MUST iniciar Active con grupos Doing/Ongoing, filas con referencias y progreso locales, breadcrumb Home → Projects, apertura/captura protegidas y acciones textuales de ancho completo. Board conserva movimiento atómico existente; actualizar conserva vista sin recargar la aplicación.

#### Scenario: Composición y vistas reales
- **WHEN** se abre Projects y se alternan sus vistas en cualquiera de los temas
- **THEN** Active aparece inicialmente con los estados Doing/Ongoing, Planned/Completed/On Hold muestran sus estados, Deadlines conserva la lista local por fecha y Board sus cinco columnas; iconos, relaciones y porcentajes provienen de los originales

#### Scenario: Captura y ancho estrecho
- **WHEN** se activa New page en un grupo o se estrecha la página
- **THEN** se prepara un borrador del estado o relación elegidos sin guardarlo, el breadcrumb y controles siguen accesibles y no hay overflow global; las filas textuales responden en todo el ancho

#### Scenario: Lectura y salida protegidas
- **WHEN** falla una lectura, llega una respuesta después de salir o se actualiza con un diálogo/bloqueo
- **THEN** se ofrece reintento sin fingir ausencia, se descartan respuestas anteriores y el bloqueo no inicia actualización ni pierde borradores; el listener se retira al desmontar

#### Scenario: Primera opción de navegación

- **WHEN** se recorren las pestañas o se abre Nav
- **THEN** Board aparece primero y las demás opciones mantienen su orden relativo

### Requirement: Página Tags con navegación y vistas locales

El escritorio SHALL presentar Tags lateral con icono sobre título, breadcrumb
Home → Tags, Nav a Tasks/Notes/Projects, captura New Tag y Recent inicial. SHALL
ofrecer Types, Recent, Fav., A-Z y Table con identidades originales, última nota
relacionada y clasificación disponibles. New page y Load more SHALL ocupar su
fila completa, acumular páginas y conservar las guardias de captura/navegación.

#### Scenario: Entrada a Tags y enlaces locales
- **WHEN** se abre Tags con datos locales disponibles
- **THEN** Recent muestra hasta diez filas iniciales, última nota y tipo, el tag
  y la última nota abren sus registros originales y Nav permite abrir las tres secciones

#### Scenario: Creación y continuación protegidas
- **WHEN** se solicita New Tag, New page o Load more
- **THEN** las dos primeras preparan una captura sin guardar automáticamente y
  la última acumula la página siguiente; navegar con cambios pendientes conserva
  Guardar/Descartar/Cancelar

#### Scenario: Primera opción de navegación

- **WHEN** se recorren las pestañas o se abre Nav
- **THEN** Types aparece primero y las demás opciones mantienen su orden relativo
