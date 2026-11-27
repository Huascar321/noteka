## MODIFIED Requirements

### Requirement: Página Notes del menú lateral

Notes SHALL abrir con icono sobre el título, New Note, y las vistas Notes/Inbox/Fav./Clips/Voice/Journal/Meetings/All. En Home y Notes, Inbox MUST listar las notas activas sin Project y ser la única vista de clasificación por proyecto. Notes MUST iniciar en Notes y mostrar relaciones, tipo y fechas Created y Modified, breadcrumb Home → Notes, captura y apertura protegidas y acciones textuales de ancho completo. All incluye todas las notas activas.

#### Scenario: Composición y vistas locales

- **WHEN** se abre Notes desde el menú lateral y se alternan sus vistas
- **THEN** se abre una página amplia en Notes y se muestran sólo resultados de la consulta vigente, con iconos y relaciones locales navegables. El listado de Tags se consulta en su propia página

#### Scenario: Paginación y captura

- **WHEN** se activa Load more o New page desde el extremo derecho de su fila
- **THEN** se acumulan notas únicas con el cursor existente o se prepara un borrador protegido sin guardarlo; las categorías de creación conservan su tipo y favorito, e Inbox deja de seleccionarse con una marca manual

#### Scenario: Actualización y salida

- **WHEN** se actualiza mediante ⌘R/Ctrl+R/F5 o se abandona la página durante una lectura
- **THEN** se conservan las vistas sin recargar el WebView, un diálogo/bloqueo impide iniciar la actualización y las respuestas de una instancia anterior no reemplazan la pantalla actual ni sus borradores

#### Scenario: Clasificar desde Inbox

- **WHEN** se selecciona Inbox en Home o en Notes y una nota activa tiene vínculos Tag o People pero carece de Project
- **THEN** el selector omite Unclassified y la nota aparece en Inbox, desaparece al vincularla a un proyecto y vuelve al quitar el último proyecto

## REMOVED Requirements

### Requirement: Tags integrado en la página Notes

**Reason**: Tags ya tiene página maestra con sus propias vistas.

**Migration**: Usar Tags desde el menú lateral o abrir una etiqueta relacionada desde la fila de una nota.
