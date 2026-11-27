## MODIFIED Requirements

### Requirement: Notes con composición de la referencia

Notes SHALL presentar encabezado, New Note, pestañas con iconos y filas compactas con arte, relaciones, tipo y fechas Created y Modified. MUST conservar apertura y creación protegidas, accesibilidad por teclado, temas, errores y cobertura de página sin cargar imágenes remotas.

#### Scenario: Notas y referencias reales

- **WHEN** se abre Notes en claro u oscuro
- **THEN** las filas muestran originales y vínculos locales, tipos como chips y fechas Created y Modified alineadas con la misma separación entre etiqueta y fecha que Scheduled; una imagen ausente usa fallback

#### Scenario: Fechas locales y de origen

- **WHEN** la nota tiene fechas de origen completas o parciales
- **THEN** cada columna usa la fecha de origen si está disponible y su equivalente local en los demás casos, con fecha visible en la zona horaria de la consulta

#### Scenario: Personas vinculadas

- **WHEN** una Note tiene personas vinculadas y aparece en una lista de Notes
- **THEN** la fila omite las personas y el detalle de la nota las muestra en Relations

#### Scenario: Lista estrecha o lectura fallida

- **WHEN** se reduce el viewport o falla una consulta
- **THEN** título, fechas y controles siguen accesibles sin overflow global, el error ofrece reintento y no se muestra como lista vacía

### Requirement: Página Notes del menú lateral

Notes SHALL abrir con icono sobre el título, New Note, y las vistas Notes/Inbox/Fav./Clips/Voice/Journal/Meetings/All. En Home y Notes, Inbox MUST listar las notas activas sin Project y ser la única vista de clasificación por proyecto. Notes MUST iniciar en Notes y mostrar relaciones, tipo y fechas Created y Modified, breadcrumb Home → Notes, captura y apertura protegidas y acciones textuales de ancho completo. All incluye todas las notas activas.

#### Scenario: Composición y vistas locales

- **WHEN** se abre Notes desde el menú lateral y se alternan sus vistas
- **THEN** se abre una página amplia en Notes y se muestran sólo resultados de la consulta vigente, con iconos y relaciones locales, sin listado técnico paralelo ni recursos remotos

#### Scenario: Paginación y captura

- **WHEN** se activa Load more o New page desde el extremo derecho de su fila
- **THEN** se acumulan notas únicas con el cursor existente o se prepara un borrador protegido sin guardarlo; las categorías de creación conservan su tipo y favorito, e Inbox deja de seleccionarse con una marca manual

#### Scenario: Actualización y salida

- **WHEN** se actualiza mediante ⌘R/Ctrl+R/F5 o se abandona la página durante una lectura
- **THEN** se conservan las vistas sin recargar el WebView, un diálogo/bloqueo impide iniciar la actualización y las respuestas de una instancia anterior no reemplazan la pantalla actual ni sus borradores

#### Scenario: Clasificar desde Inbox

- **WHEN** se selecciona Inbox en Home o en Notes y una nota activa tiene vínculos Tag o People pero carece de Project
- **THEN** el selector omite Unclassified y la nota aparece en Inbox, desaparece al vincularla a un proyecto y vuelve al quitar el último proyecto

## ADDED Requirements

### Requirement: Iconos rellenos de secciones

Las secciones principales SHALL mostrar el mismo icono relleno en la barra lateral y sus cabeceras. Notes → All SHALL usar el mismo icono que Notes.

#### Scenario: Navegar entre secciones

- **WHEN** el usuario abre una sección desde la barra lateral
- **THEN** el icono conserva su relleno durante la animación y coincide con la cabecera de la sección
