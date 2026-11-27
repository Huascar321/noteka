# Página Notes

La entrada Notes del menú abre una página amplia con breadcrumb Home → Notes,
icono propio sobre título y el botón New. Las ocho
pestañas son Notes, Inbox, Fav., Clips, Voice, Journal, Meetings y All. Notes es
la vista inicial; sus reglas son las de la [biblioteca local](notes-reference.md).
All conserva todas las notas activas, incluidas páginas de otras bases importadas.

Las filas muestran arte local, relaciones navegables, tipo y las fechas
Created y Modified. Las etiquetas relacionadas abren su detalle desde la fila
de la nota. El listado general se consulta en [Tags](tags-reference.md).
Las personas vinculadas se muestran en Relations dentro de la nota.

## Lectura y captura

Notes carga diez filas por página y mantiene su vista, cursor, carga y error.
Load more acumula originales únicos y desaparece al terminar. Load more y
New page textuales responden en toda la fila. La acción de creación queda en el
botón New de la barra de vistas. La cobertura queda dentro de Opciones de vista.

⌘R en macOS, Ctrl+R en Windows/Linux o F5 actualiza Notes, conserva la vista y evita recargar el
WebView. No inicia consultas si hay diálogo/bloqueo, composición o repetición;
las páginas inactivas no ejecutan ese atajo. Al salir se descartan lecturas tardías.

New/New page preparan un borrador mediante las guardias existentes.
Crear desde Clips/Voice/Journal/Meetings preselecciona el tipo; Fav. preselecciona
su favorito e Inbox ya no es una marca manual.
No hay escritura hasta guardar. Voice clasifica notas; no graba ni transcribe.
Abrir una nota o relación conserva el editor y breadcrumb compartidos.
El [detalle de Note](note-detail.md) presenta propiedades locales compactas,
relaciones y cuerpo editable con inicio visible cuando está vacío.

## Alcance técnico

NotesPage reutiliza HomeReader, ReadQueue y home.query. Rust conserva filtros,
orden, procedencia y resúmenes; no hay cambios de contratos, SQLite, documentos,
relaciones ni importación de datos. Las variantes opcionales preservan Home y el
editor individual. Se reutiliza la composición de [ADR0043](decisions/0043-tasks-page-and-contextual-breadcrumb.md).

Ver [revisión y límites](verification-notes-page.md).
