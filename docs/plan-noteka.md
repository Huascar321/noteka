> Extensión 07/11/2026: `share-liquid-overlay-transitions` comparte la transición
> Due aceptada (400/200 ms) entre menús, pickers, herramientas, Nav/opciones,
> Search, Settings, confirmaciones y Center peek. Los diálogos y Center peek
> revelan contenido real desde el inicio, recortado al vidrio detrás del texto.
> Material y texto separados,
> buffers y foco conservados; nativos y disclosures documentales mantienen su
> patrón. Ver [inventario y evidencia](verification-liquid-overlays.md).
> Cambio local activo, sin sync/archivo ni publicación.

> Ajuste 07/11/2026: `animate-due-calendar-liquid-morph` aproxima la continuidad
> Liquid Glass de Apple en Due de Task: superficie desde el rectángulo del campo,
> expansión elástica 400 ms, texto independiente y repliegue 200 ms desde el frame
> actual. Conserva selección/guardado, teclado, foco y fallbacks accesibles.
> Fuentes primarias y verificación en [evidencia](verification-due-liquid-morph.md).
> Ensayo web local, sin equivalencia de refracción nativa ni sync/archivo.

> Corrección de animación 5/11/2026: `keep-ascii-animation-behind-popups` mantiene la portada ASCII de Home animándose bajo Settings, Search y Center peek mientras Home siga visible; el foco y `blocked` no detienen el canvas. Full page, pestaña inactiva, documento oculto, portada fuera de vista y movimiento reducido conservan la pausa. Ver [verificación](verification-ascii-popup-animation.md). Delta activo sin sync/archivo.
>
> El 22/11/2026 se extendió el inglés a las validaciones del núcleo y las etiquetas accesibles del escritorio. Se conserva el texto del usuario y se reconocen los encabezados históricos del importador.
>
> Revisión del 22/11/2026: Home y Notes ofrecen Inbox como única vista de notas sin proyecto. Las etiquetas y las personas vinculadas no excluyen una nota. La consulta histórica sigue disponible para clientes. Ver [ADR0059](decisions/0059-derived-inbox.md).
>
> Revisión Inbox 5/11/2026: el usuario cambia la decisión PARA y convierte Inbox en un conjunto derivado. Tasks y Notes muestran activos sin relación Project; vincular a un proyecto los saca y quitar el vínculo los devuelve. Se retira la marca manual y la tab Unclassified de Tasks; Notes conserva Unclassified (biblioteca sin Tag/Project/People). `payload.inbox` queda inerte, sin migración. Ver [ADR0059](decisions/0059-derived-inbox.md) y [verificación](verification-derived-inbox.md).
>
> Revisión PARA 5/11/2026: el usuario conserva Inbox manual y elige una vista automática separada Unclassified. Tasks comprueba ausencia local de Project; Notes, de Tag/Project/People. Content no está modelado. Los tipos Daily y Journal son distintos y comparten la vista Journal; se incorporan los demás tipos observados y se corrige la recuperación explícita de Voice Note. Ver [revisión](verification-para-consistency.md). Sin recuperación de datos reales, sync, archivo ni push.
>
> Consolidación visual 4/11/2026: el usuario autoriza guardar los siete cambios Liquid Glass aceptados en un commit local conjunto. `document-liquid-glass-system` consolida la [guía obligatoria](design-system.md) con recetas, tokens, estados, accesibilidad y [29 screenshots sintéticos reproducibles](design/liquid-glass/README.md). No cambia el comportamiento del producto; los deltas siguen activos sin sync/archivo y no se publica remotamente. Sustituye las restricciones anteriores de «sin commit adicional» para esta serie.
>
> Actualización 4/11/2026: `add-project-task-board` agrega `doing` a las tareas y List/Board al detalle de Project. Board tiene columnas To Do/Doing/Done, tarjetas con vencimiento, New task por columna y movimiento por arrastre o selector con CAS. El núcleo trata doing como pendiente; no hay migración. Calendar, comentarios y orden manual quedan fuera. Ver [guía](project-detail.md), [ADR0058](decisions/0058-task-status-and-project-board.md) y [verificación](verification-project-task-board.md).
>
> Actualización 29/10/2026: `fix-native-project-board-dragging` usa puntero e indica el destino; las pruebas sintéticas de Chromium/WebKit pasaron, pero el arrastre completo en Tauri/macOS sigue sin confirmarse. Ver [verificación](verification-native-project-dragging.md).
>
> Actualización 28/10/2026: `coordinate-window-refresh` coordina lecturas por workspace, conserva resultados anteriores durante actualizaciones compatibles y protege borradores y Board; el foco físico macOS y escrituras concurrentes app/CLI/MCP pasaron con datos sintéticos. Sus tres requisitos se sincronizaron y el cambio se archivó con 8/8 tareas. Ver [ADR0057](decisions/0057-workspace-refresh-coordination.md) y [verificación](verification-focus-refresh.md).
>
> Actualización 28/10/2026: `upgrade-bundled-sqlite` actualiza el motor incluido a 3.54.1 sin migración y está archivado sin deltas de spec; las limitaciones de la suite amplia y las mediciones sintéticas constan en [verificación](verification-focus-refresh.md). Los procesos anteriores necesitan reinicio/reemplazo.
>
> Actualización 28/10/2026: `fix-native-project-board-dragging` desactiva la captura de arrastre de Tauri y protege los drops externos; el flujo de navegador pasó con datos sintéticos, pero el drop nativo completo aún no se pudo confirmar. Ver [verificación](verification-native-project-dragging.md).
>
> Actualización 28/10/2026: `align-task-block-editor` extiende a Task la escritura contextual de bloques de Notes, conservando documentos opcionales y guardado explícito. Las menciones históricas que mantienen la presentación anterior de Task describen etapas previas. Ver [guía](task-page-content.md).
>
> Actualización 26/10/2026: `add-home-weather` implementa clima optativo con Open-Meteo, ubicación actual en macOS sin selección manual y caché local; pendiente de verificación nativa de red y archivo. Ver [verificación](verification-home-weather.md). Las menciones históricas de clima pendiente describen etapas anteriores.

> Experimento visual 4/11/2026: `refine-sidebar-liquid-glass` aproxima la cápsula activa del menú lateral a la referencia macOS con tinte gris translúcido, borde luminoso direccional y reflejos interiores. El estado anterior está guardado en `affca8a`. Conserva navegación, densidad, Jelly y ventana opaca; el acabado fue aceptado por el usuario y se extiende a cuatro controles en `extend-liquid-glass-controls`; ambos deltas siguen sin sincronizar ni archivar. Ver [evidencia](verification-sidebar-liquid-glass.md).

> Extensión visual 4/11/2026: `extend-liquid-glass-controls` comparte el material del sidebar con pestaña superior activa, breadcrumb, indicador de vistas y New. La navegación usa vidrio neutro con distinto relieve; New usa un tinte derivado del primario con margen para texto blanco. Conserva operaciones, tamaño y preferencias accesibles. Ver [verificación](verification-liquid-glass-controls.md).

> Ajuste visual 4/11/2026: `refine-sidebar-search-capsule` adapta Search del lateral a la referencia del usuario: cápsula gris clara, borde fino y reflejos interiores discretos, sin blur; conserva la apertura del buscador y su atajo. Ver [verificación](verification-sidebar-search-capsule.md).

> Continuidad visual 4/11/2026: `unify-liquid-glass-tools-and-popovers` extiende el material aprobado a herramientas agrupadas con New independiente, campo del popup Search, marcos de menús/pickers y selector segmentado ASCII/Photo. Conserva operaciones, posición y preferencias; ver [verificación](verification-glass-tools-and-popovers.md). Delta activo sin sincronización ni archivo.

> Continuidad visual 4/11/2026: `refine-people-and-note-glass` incorpora marcos sólidos con reflejo tenue en People, cápsulas de relaciones y material de campo en Tag/Type. La cabecera de Note agrupa bloqueo, refresco, estado y menú. La revisión posterior mantiene Tag en 32 px con un destino/vacío, reserva la flecha y conserva el material del marco bloqueado como Type. Conserva fotos, colores semánticos, controles HTML, operaciones y guardias; ver [verificación](verification-people-and-note-glass.md). Delta activo sin sincronización ni archivo.

# Noteka: plan de producto, arquitectura y desarrollo

**Cierre de detalles 26/11/2026.** Side peek usa un chevron hacia la derecha y Center peek una X. Full page también usa una X cuando conserva una vista de origen.

Center peek mantiene la atenuación de la vista de origen al mover el puntero entre el detalle y el fondo. La atenuación y el panel se desvanecen juntos al cerrar.

Los destinos abiertos desde una propiedad vinculada de Task o Note muestran Back debajo de la barra. El regreso recupera el origen con la guardia de cambios pendientes.

**Foco 25/11/2026.** El escritorio usa una marca inferior en los controles al navegar con teclado. Los bloques conservan su aspecto al seleccionarse o abrir su menú.

**Grupos de tareas 25/11/2026.** En Tasks y Home, la flecha izquierda pliega
las tareas y el nombre del proyecto abre su detalle.

**Propiedades de detalle 25/11/2026.** Los grupos de Relations y las propiedades
multivalor tienen hasta dos valores visibles y +N con una lista flotante buscable.
El editor vacío de Task muestra Task with Sub-Tasks y el de Note sus propias opciones de estructura.
Ver [design system](design-system.md#componentes-e-interacción).

**Detalle de Task 25/11/2026.** Status adopta el material flotante de Project
y Due con una opción marcada. Cambiar el valor sigue editando el borrador hasta
Save. Ver [design system](design-system.md#componentes-e-interacción).

**Claridad temprana 10/11/2026:** `accelerate-popup-content-reveal` responde al
pedido posterior de reducir el tiempo borroso: menús/pickers pasan de 400 a
160 ms de entrada y el contenido alcanza opacidad completa en 100 ms sin espera
inicial. Diálogos/Due conservan material de 400 ms y todos los cierres 200 ms.
La apariencia final y las mejoras de rendimiento se conservan. Ver
[verificación](verification-popup-reveal.md).

**Rendimiento 10/11/2026:** `improve-native-render-scheduling` prepara el recorte
de overlays fuera del tick, reproduce WAAPI sin seeks por frame, clasifica rueda
pasivamente y acota diagnóstico/composición del canvas. Side peek conserva
260 ms, usa transform, agrupa resize de buffers y habilita el documento fresco
sin esperar metadatos secundarios ni precargarlo dos veces desde una fila.
Mantiene apariencia,
400/200 ms y velocidad de la portada. Ver
[verificación y límites](verification-render-scheduling.md). El vidrio y su guía
están guardados por separado en `3115aeb`; la optimización sigue local.

**Material compartido 10/11/2026:** `share-clear-popup-glass` extiende el vidrio
gris transparente aceptado en Search a todos los popups que usaban el material
anterior, incluidos Settings, confirmaciones, menús, pickers, editor, Due y
tooltips. Sustituye la separación visual del primer ajuste de Search.
Ver [design system](design-system.md) y [verificación](verification-clear-popup-glass.md).
El refinamiento posterior aclara los blancos a `#eeeeeead` sin cambiar alfa,
blur ni tema oscuro, por pedido del usuario.

**Primer ajuste visual 10/11/2026:** `clarify-search-glass` dio a Search una variante
gris transparente con desenfoque corto y sin velos blancos en sus hijos,
inspirada en la cápsula de referencia del usuario. En ese paso Settings conservó su receta;
la extensión compartida posterior la sustituye.
Ver [design system](design-system.md) y [verificación](verification-search-clear-glass.md).
Sin cambios de datos, operaciones ni transparencia de ventana al escritorio.

**Identidad aprobada e implementada 05/11/2026:** `adopt-peeled-note-identity`
integra la «n» azul de nota adhesiva despegada, nombre liviano, marca local en
bienvenida/sidebar/favicon y catálogo nativo por capas de macOS con fallback.
No modifica datos, contratos ni navegación. Ver [identidad](brand.md),
[galería de producción](design/brand/README.md) y [verificación](verification-brand.md).
El delta permanece activo; no implica publicación, sync o archivo.

> Continuidad visual 4/11/2026: `refine-save-guard-glass` extiende el material compartido a la guardia de cambios pendientes y sus acciones. Save/Retry y Save and continue comparten vidrio teñido; Cancel/Discard son neutros. Conserva guardias, datos y estados; ver [verificación](verification-save-guard-glass.md). Delta activo sin sincronización ni archivo.

> Continuidad visual 4/11/2026: `refine-settings-and-search-glass` comparte vidrio translúcido entre Settings y Search, reemplaza los velos blancos acumulados y unifica sus campos Search con el acceso lateral (32 px/13 px). Conserva funciones, datos y alternativas accesibles; ver [verificación](verification-settings-and-search-glass.md). Delta activo sin sincronización ni archivo.

Fecha de referencia: **11 de octubre de 2026**, zona `America/La_Paz`.

Este documento está escrito para una persona o IA que no participó de las conversaciones originales. Contiene el objetivo del producto, las decisiones tomadas, una arquitectura propuesta, requisitos, fases y criterios para continuar. Los chats son antecedentes; no hacen falta para ejecutar el plan.

**Jelly lateral al26/10/2026:** el usuario elige el mismo rebote de Tasks para
Home, Tasks, Notes, Projects, Tags, Goals, People, Search y Collections. Una receta
CSS compartida, mismos keyframes/intensidad y ciclo ralentizado de700 a1000ms por
pedido posterior del usuario; limpieza a1050ms y figuras/SVG estáticos intactos.
Sin cambios de navegación, reproductor, datos o dependencias.
Ver [guía](icons.md) y [evidencia](verification-sidebar-jelly.md).
`unify-sidebar-jelly-motion` queda pendiente de sync/archivo.

**Texto de acciones al26/10/2026:** botones primarios y atajos en blanco por
elección del usuario, conservando fondo/hover/estados de la paleta. Build y30
checks headless en ambos temas aprobados; sin cambios de dominio o datos.
Ver [Settings](settings.md) y el cambio `fix-primary-button-text-color`, pendiente de sync/archivo.

**Iconografía al26/10/2026:** `replace-ui-icons-with-icona` sustituye el catálogo
AnimateIcons por85 claves locales Icona:53 Fill y32 bold, con equivalentes
documentados. Nueve escenas CSS oficiales al clic lateral, un ciclo de700ms y
restauración exacta/cancelación a750ms. Sin React, dependencia nueva, CDN,
migración o modificación de entidades. Imágenes y colores conservados. Build,
catálogo/movimiento Chromium y WebKit y UI de producción headless verificados;
sin nueva aceptación nativa. [Guía](icons.md), [ADR0055](decisions/0055-local-icona-fill-bold.md)
y [evidencia](verification-icona.md). Delta pendiente de sincronización/archivo.

**Koi con el color primario al05/11/2026:** en `add-random-ascii-cover-scenes`,
las manchas de los koi principales y secundarios adoptan el color primario
elegido en Settings, tomando el tono del acento con la mitad de su saturación y
extremos de luminosidad contenidos por tema; aletas, cola, ojos y brillos conservan el segundo tono neutro.
La portada se repinta en vivo al cambiar acento o tema, sin remontar escena ni
escribir datos/preferencias; un acento inválido recupera el azul inicial.
Tiburones y medusas quedan intactos. Seis pruebas nuevas de paleta y las doce
existentes aprobaron; svelte-check, matriz visual azul/naranja/violeta a
1000/420px en ambos temas, actualización en vivo y preservación de las otras
escenas verificadas. [Guía](ascii-cover-scenes.md) y
[evidencia](verification-ascii-cover-scenes.md). Delta pendiente de sync/archivo.

**Profundidad y ambiente de tiburones al26/10/2026:** tercer tiburón menor/tenue
con la misma malla, profundidad mayor y ruta propia; cuatro actores originales
conservados. Luz ondulante ASCII y relieve rocoso tenue en una sola esquina,
con atlas/tiempo activo/fundido existentes. Build,12 pruebas puras,12 casos
visuales,19 observaciones de preservación/modelo/ambiente,9 muestras de fundido
y seis direcciones medidas aprobaron. Ocho capturas koi/medusas idénticas.
Sin cambios de dominio/preferencias ni nueva aceptación nativa.
[Evidencia](verification-ascii-cover-scenes.md).

**Cuadrícula común al26/10/2026:** koi y medusas incorporan la misma grilla tenue
de tiburones, preparada por tamaño/DPR/tema/tinta y detrás de fauna/ambiente.
Build,11 pruebas existentes,12 casos visuales,16 comparaciones de grilla y
preservación en ambos temas/1000/420px/DPR1/2, y9 muestras de fundido aprobaron.
Sin cambios de dominio/preferencias ni nueva aceptación nativa.
[Evidencia](verification-ascii-cover-scenes.md).

**Ambiente de medusas al26/10/2026:** cinco secundarias en ancho amplio/tres en
estrecho reutilizan campana/lóbulos/tentáculos, con escala y contraste de fondo.
Burbujas y partículas cian/violeta comparten tiempo activo, fundido y resize;
dos corales en abanico en las esquinas inferiores y rayos tenues desde arriba
completan los bordes sin ocupar el centro. Sin otro reloj ni mezcla de fauna.
Build,11 pruebas existentes,12 casos visuales,21 observaciones de preservación/
ambiente/caché y9 muestras de fundido aprobaron en el último seguimiento;
se midieron las seis direcciones de fundido. Koi idéntico en ocho comparaciones.
Sin nueva aceptación nativa ni cambios de dominio/preferencias.
[Guía](ascii-cover-scenes.md) y [evidencia](verification-ascii-cover-scenes.md).

**Koi del fondo legibles al26/10/2026:** ocho secundarios en ancho amplio/cinco
en estrecho usan el mismo modelo, manchas, aletas y cola que los grandes, con
longitud aproximada67–90px/42–56px y opacidad menor. Dos pasadas reutilizan campo
y atlas; protagonistas pintados al final. Algas/burbujas y las tres escenas con
42s/fundido1,4s se conservan. Build,11 pruebas existentes,12 casos visuales,
17 observaciones de preservación/ambiente,2 de modelo compartido y9 muestras de
fundido aprobaron. Sin nueva aceptación nativa o cambios de dominio/preferencias.
[Guía](ascii-cover-scenes.md), [evidencia](verification-ascii-cover-scenes.md).

**Ambiente de koi al26/10/2026:** seguimiento de `add-random-ascii-cover-scenes`:
pececitos lejanos, algas ASCII ondulantes y burbujas ascendentes, sólo detrás de
los koi principales. Densidad/contraste secundarios y menores en420px; atlas
reutilizado, mismo tiempo activo y fundido. Once pruebas existentes,12 casos
visuales,9 muestras de transición,17 observaciones de preservación/ambiente y
build aprobaron. Sin cambios de tiburones/medusas, datos, preferencias, reloj o
dependencias ni aceptación nativa nueva. [Guía](ascii-cover-scenes.md) y
[evidencia](verification-ascii-cover-scenes.md).

**Tres escenas restauradas al26/10/2026:** el usuario descartó la mezcla y pidió
volver a las variantes de `2d43a66`: tiburones, koi y medusas por separado,
42s activos por escena, inicio/orden aleatorios y fundido1,4s. En ese retorno,
siete módulos coincidían con el checkpoint y App/style conservan el arreglo del scrollbar.
Retirados módulo mixto/prueba específica;11 pruebas existentes,12 casos visuales,
9 muestras de fundido y build aprobaron. El delta final de `combine-ascii-ocean-life`
sólo modifica el lateral; no elimina los requisitos de variantes de
`add-random-ascii-cover-scenes`. Deltas pendientes de sync/archivo, sin nuevos
datos/preferencias o aceptación nativa visual. [Guía](ascii-cover-scenes.md) y
[evidencia](verification-ascii-cover-scenes.md).

**Antecedente descartado — ajuste de densidad al26/10/2026:** seguimiento de
`combine-ascii-ocean-life`: seis figuras principales (2 tiburones,2 koi,2 medusas),
dos peces ambientales discretos, tamaños menores y rutas más separadas. Fondo
con escala/contraste más bajos y elenco estable al cambiar el ancho. Seis pruebas
focalizadas y20 casos visuales nuevos aprobaron; build sin diagnósticos Svelte,
sin nueva aceptación nativa de apariencia. Los checkpoints anteriores permanecen.
[Guía](ascii-cover-scenes.md) y [evidencia](verification-mixed-ocean.md).

**Antecedente descartado — experimento combinado al26/10/2026:** el commit local `2d43a66` conserva todo
el avance anterior y las tres escenas ASCII. `combine-ascii-ocean-life`, en
`codex/combined-ascii-ocean`, reemplaza la alternancia por fauna simultánea con
profundidad/escala/contraste por individuo: 11 animales, nueve en estrecho. Orden
global entre especies, geometría/nado y reloj conservados. El lateral separa su
scroll vertical del borde interior de resize y no tiene overflow horizontal,
incluidos mínimos a320px. Build, 16 pruebas puras, 37 checks de App y 20 casos
visuales aprobados; API original del océano comparada con12 bitmaps idénticos al
checkpoint. Canvas p95 hasta2,9ms, sin acreditar120Hz físicos o nueva aceptación
nativa. Sin cambios de dominio/datos; Meeting Notes sigue0/19. Deltas pendientes:
sincronizar el cambio de variantes antes del combinado, que retira su regla de
alternancia. [Guía](ascii-cover-scenes.md), [ADR0053](decisions/0053-shared-depth-ascii-composition.md)
y [evidencia/límites](verification-mixed-ocean.md).

**Paneles y portada al 26/10/2026:** `resize-workspace-panels` y
`add-random-ascii-cover-scenes` implementados y verificados localmente. Menú y
Side peek ajustables con mouse/teclado y memoria local, máximos 35%/65% de ventana.
Side mayor a 45% excluye al menú (umbral actualizado el 27/10/2026); alternar los oculta conservando editor e
historial. Movimiento reversible de 260ms y reducido inmediato. Indicador ahora
de 24px con paso de 14px y marcas de 2px. ASCII alterna tiburones, koi
naranja/blanco y medusas cian/violeta: inicio/orden aleatorios estables, 42s
activos por escena y fundido de 1,4s. Render local propio, referencias atribuidas,
pausas y repintado inmediato conservados. Build y 16 pruebas puras aprobados;
71 checks de App, 12 combinaciones visuales y nueve muestras de fundido headless.
Sin cambios de Rust/contratos/dependencias/datos ni aceptación nativa nueva.
`resize-workspace-panels` sincronizado y archivado el 27/10; el delta ASCII sigue pendiente. Meeting Notes sigue 0/19.
[Paneles](panel-widths.md), [escenas](ascii-cover-scenes.md),
[evidencia de paneles](verification-panel-widths.md) y
[evidencia ASCII](verification-ascii-cover-scenes.md).

**Orientación y peeks al 26/10/2026:** `add-persistent-scroll-outline` y
`add-detail-peek-modes` implementados y verificados localmente. Home conserva seis
marcas persistentes; Note, título y H1/H2/H3. Los detalles abren inicialmente en
Side peek derecho, con Center peek, Full page y New tab en Switch peek mode y
default global local validado. Editor/historial/buffers permanecen entre modos;
guardias agregadas incluyen peeks inactivos y orígenes cubiertos. Compilación y
127 comprobaciones headless aprobadas (27 outline + 100 integración de peeks),
ambos temas/420px. Sin Rust, migración, datos personales ni nueva aceptación
nativa. Deltas pendientes de sincronización/archivo; Meeting Notes sigue 0/19.
[Guías](detail-peek.md), [outline](scroll-outline.md), [ADR0050](decisions/0050-session-detail-peeks.md)
y [evidencia/límites](verification-detail-peek.md).
Primer seguimiento visual: marcas de 2px, paso de 16px y sin brillo; reemplazado
por el ajuste de 24px/paso de 14px documentado arriba.

**Editor de Notes al 26/10/2026:** `refine-notion-note-editor` implementado y
verificado localmente: página de escritura, barra sobre selección, slash filtrable
y controles laterales para insertar, transformar y reordenar bloques. Por pedido
posterior, Export/External resources/Attachments pasan a la cabecera de Note.
Build y 59 comprobaciones headless con SQLite sintético aprobados; sin cambios de
formato, contratos o migraciones. Task/Goal/Milestone conservan su presentación;
Meeting Notes sigue propuesto 0/19. Deltas pendientes de sincronización/archivo.
[Guía](note-editor.md) y [evidencia/límites](verification-note-editor.md).
Seguimientos del mismo día: ayudas inferiores redundantes retiradas de Note;
diálogo de salida Cancel/Discard/Save and continue con iconos y separación.
Catálogo local 79 SVG, build y 29 comprobaciones focalizadas aprobados.
El seguimiento inicial limitó los controles laterales al hover del bloque,
conservando teclado explícito y arrastre; build y 25 comprobaciones headless
aprobados. El pedido posterior extiende esa franja a ambos márgenes de su propio
panel, conservando altura real y exclusión de huecos/popovers/otros paneles.
Build y 82 comprobaciones headless focalizadas aprobados, incluidos código,
scroll/resize, temas claro/oscuro y 420 px; documento/IDs/revisión intactos.
El siguiente ajuste permite continuar con un párrafo al pulsar el espacio
inferior de Note, reutilizando un párrafo final vacío. Build y 74 comprobaciones
headless focalizadas aprobados: foco/escritura, cinco tipos de final, repetición,
selección/controles/bloqueo, undo/redo, save/reopen, ambos temas y 420 px. Cambio
8/8; deltas aún pendientes de sincronización/archivo.
Seguimiento de cabecera: `…` agrupa Export/External resources/Attachments y
Archive/Restore con icono/texto, teclado y paneles/campos/guardias conservados.
Build y 49 comprobaciones headless aprobaron, incluidos archivo/restauración,
ambos temas/420 px, Note nueva y compatibilidad de Task. Catálogo 83 SVG; cambio
9/9, pendiente de sincronización/archivo y sin aceptación nativa nueva.

**Bloqueo de Notes al 26/10/2026:** `add-note-page-lock` agrega page_locked
opcional validado en Rust, Lock page en `…` y Locked/Re-lock con apertura temporal
por instancia. Guardias de borrador y protección de título/cuerpo/propiedades/
relaciones, sin migración SQL ni operación nueva; ver ADR0054. Build, tres pruebas
Rust nuevas y 79 comprobaciones headless aprobaron. Regresión core: 326 aprobadas,
6 fallos heredados reproducidos en HEAD y 16 ignoradas; no se alteraron sus
aserciones. [Evidencia y límites](verification-page-lock.md). Deltas pendientes
de sincronización/archivo; no se acredita aceptación nativa nueva.

**Corrección ASCII al 25/10/2026:** `fix-ascii-resize-flicker`, archivado **2/2**,
corrige el bitmap
vacío entre resize y RAF durante la transición del lateral; repintado inmediato
y reloj continuo, sin modificar trayectorias o duración del menú. Compilación,
siete pruebas existentes y doce comprobaciones headless aprobadas; reproducción
32/33 bitmaps vacíos antes y cero después. Sin cambios de specs/datos ni nueva
aceptación nativa. [Evidencia](verification-ascii-resize-flicker.md).

**Alineación y transición del lateral al 25/10/2026:**
`align-titlebar-and-animate-sidebar` implementado, verificado, sincronizado y
archivado **3/3**: controles de barra
centrados, posición Mac ajustada y transición reversible de 260 ms en ambos
sentidos, con movimiento reducido inmediato. Compilación y 56 comprobaciones
headless aprobadas; posición nativa aplicada al próximo inicio y aceptación del
host pendiente. Sin datos/contratos modificados. [Guía](window-titlebar.md) y
[evidencia](verification-titlebar-alignment.md).

**Consistencia y preferencias al 25/10/2026:**
[`unify-navigation-appearance`](../openspec/changes/archive/2026-10-25-unify-navigation-appearance/proposal.md)
implementado, verificado, sincronizado y archivado **4/4**. Home, Tasks, Notes, Projects, Tags, Goals y
People comparten las formas del breadcrumb, sin rellenos ni flechas superpuestas,
con el mismo acento. Settings → Preferences permite Blue inicial, cinco colores
adicionales y Custom con rueda/controles precisos; preferencia local validada,
contraste por tema y fallos recuperables. Textos propios de la interfaz en inglés,
con originales y marcadores importados conservados. Compilación, 56 comprobaciones
headless actuales y 18 paletas aprobadas; sin suites históricas, datos personales,
proveedores ni aceptación nativa nueva. [Guía](settings.md),
[iconos](icons.md) y [revisión](verification-appearance.md).

**Settings al 25/10/2026:** [`add-sidebar-settings-popup`](../openspec/changes/archive/2026-10-25-add-sidebar-settings-popup/proposal.md)
implementado, verificado, sincronizado y archivado **3/3**. El lateral queda con Settings/engranaje, sin punto azul ni
«En tu equipo». Popup inspirado en la referencia: navegación por secciones,
búsqueda y panel adaptable. Preferencias contiene Tema; Workspace/General,
ruta y cambio protegido. Conserva tema, buffers y guardias de todas las pestañas.
Compilación y 33 comprobaciones headless aprobadas en ambos temas/420 px; sin
datos personales ni aceptación nativa nueva. [Guía](settings.md) y
[evidencia](verification-settings.md).

**Dispersión ASCII al 25/10/2026:** [`spread-ascii-ocean-paths`](../openspec/changes/archive/2026-10-25-spread-ascii-ocean-paths/proposal.md)
implementado, verificado, sincronizado y archivado **3/3**. Centros/radios/fases reparten tiburones y peces
pequeños por distintas zonas y alturas, conservando estilo y nado. Catorce
checks, compilación y revisión headless en ambos temas/420 px aprobados;
muestreo de treinta minutos confirma menos agrupaciones de centros, sin prometer
cero cruces. [Revisión](verification-ocean-spread.md).

**Nado ASCII de día/noche, 24–25/10/2026:** `refine-shark-swimming-reference`
está implementado, verificado, sincronizado y archivado **4/4** como
[`2026-10-25-refine-shark-swimming-reference`](../openspec/changes/archive/2026-10-25-refine-shark-swimming-reference/proposal.md). Cuerpo/cola se
articulan sin alargar segmentos; aletas/normales acompañan la curva, recorridos
suavizan extremos y la profundidad ordena solapamientos. Celdas de 6×8 px, tonos
gris azulados/oliva/dorados por tema y bancos de puntos siguen ambos videos.
Catorce checks existentes, compilación y revisión headless en ambos temas/420 px
aprobados; ≈60 FPS observados, p95 Canvas aislado hasta 2,1 ms. Cadencia/pausas,
Home, preferencias, datos y dependencias conservados. [Guía](ascii-ocean-cover.md)
y [evidencia](verification-shark-swimming.md); no acredita pantalla física de 120 Hz.

**Referencia previa de peces ASCII al 24/10/2026:** el video aportado por el usuario guía
una vista más cenital, celdas rellenas y glifos de contraste con acentos discretos.
Dos tiburones, un pez compacto y otro alargado tienen mallas/cadencias propias;
fondo de grilla fina y trazos lejanos. Se conserva el reloj de hasta 120 FPS,
pausas y estabilidad. Catorce checks, compilación y revisión del componente
compilado aprobados en ambos temas/420 px, con p95 Canvas aislado hasta 1,6 ms.
Sin cambios de Home, controles, datos o dependencias. [Guía](ascii-ocean-cover.md)
y [revisión](verification-shark-day-reference.md).

**Base de océano ASCII al 24/10/2026:** silueta/nado afinados, caracteres con grilla local,
atlas y buffers reutilizados, más partículas, peces y luz tenue. Cadencia hasta
120 FPS con tiempo activo y pausas anteriores conservadas; no implica aceptación
de una pantalla de 120 Hz. Doce checks, compilación y revisión del componente
compilado con Playwright aprobados, incluidos temas, 420 px y mediciones Canvas.
Sin cambios de Home/datos/preferencias/dependencias. [Guía](ascii-ocean-cover.md)
y [revisión](verification-ascii-ocean-cover.md).

**Detalles Goal/Person al 24/10/2026:** referencias reales de Notion acreditadas
y capturadas con Playwright. Goal usa Status/Tag/Progress canónico y tabla de
hitos, conservando exactamente editor/documento y acciones actuales. Person usa
foto local como portada, campos editables en View details y contexto operativo
Notes/Projects/Tasks, con captura y relaciones existentes; no recibe cuerpo libre.
Compilación y revisión UI de borrador en copia, con simulaciones acotadas; sin
modificar datos ni ampliar modelos. [Guía](goal-person-detail.md) y
[revisión](verification-goal-person-detail.md).

**Detalle de Tags al 24/10/2026:** referencia real de Notion identificada y
capturada con Playwright. Portada decorativa, Type/Favorite, contador Rust y
Notes/Clips con contexto/cursor; Tasks y demás relaciones conservadas. No se
inventan jerarquía ni vínculos de la fuente. Compilación y revisión UI de borrador
en copia, con simulaciones de error/paginación; sin datos modificados,
proveedores o aceptación nativa. [Guía](tag-detail.md) y
[revisión](verification-tag-detail.md).

**Herramientas y detalle Project al 24/10/2026:** el único Más opciones
compartido se reemplaza por grupos de iconos con paneles, tooltip y teclado.
Notes usa Exportar/Recursos externos/Adjuntos; otros contextos sólo grupos
aplicables, conservando condiciones y estado al cerrar. Project toma su jerarquía
de una captura real de Notion, con portada decorativa local, propiedades/resumen
Rust, relaciones y Tasks/Notes del contexto canónico, cursor y guardias existentes.
Sin cambios Rust/contratos/SQLite/dependencias ni datos. Compilación y revisión UI
en copia, con fallos/DTOs simulados, sin proveedores ni persistencia/IPC nativo.
[Herramientas](page-tools.md), [Project](project-detail.md),
[ADR0049](decisions/0049-page-tool-groups-and-project-detail.md) y
[revisión](verification-project-detail-tools.md).

**Detalle de Notes al 24/10/2026:** composición con icono/título,
Tag/URL/Favorite/Type, relaciones reales y cuerpo visible. Tipo/favorito son
locales y editables; URL y propiedades del export son lectura en View details.
El párrafo repetido del export Notes sólo se proyecta con fuente, marcador,
anclas exactas y nombres admitidos; se recompone íntegro al editar. Entrada con
Enter, `/` y estructuras de Note vacía; Task/Goal/Milestone conservan sus flujos.
Sin cambios Rust/contratos/SQLite ni nuevas dependencias. [Guía](note-detail.md)
y [revisión acotada](verification-note-detail.md).

El selector actual de Type usa el menú compartido de propiedades. Cada opción
muestra un icono del catálogo de Noteka junto a su nombre.
La Note vacía abre con el párrafo de escritura y los comandos de bloques en `/`.
Las Notes normalizadas muestran la información de revisión en Page info.
Relations admite proyectos múltiples y personas desde el borrador.

**Contenido Task al 24/10/2026:** documento enriquecido opcional en la misma Task,
con CRUD/CAS compartido, sin migración ni nuevas operaciones. Detalle con
Status/Project/Due, campos secundarios en View details y cuerpo visible con `/`,
Enter desde título y estructuras Página vacía/Lista de pasos/Notas de tarea.
Las Tasks sin cuerpo no se rellenan al abrir; Notes mantiene sus defaults.
Compilación CLI/host/UI e inspección del borrador en copia; sin suites ni prueba
de persistencia/IPC nativos. [Guía](task-page-content.md),
[ADR0048](decisions/0048-task-owned-documents.md) y
[revisión](verification-task-page-content.md).

**Barra superior al 24/10/2026:** una fila de 44 px integra control lateral,
pestañas y nueva pestaña. Mac conserva sus controles mediante overlay; Windows
incorpora controles propios y web los omite. El lateral se pliega también en
escritorio sin recrear paneles. Compilación frontend/host Mac e inspección sobre
copia local; aceptación nativa Mac/Windows pendiente, Windows diferida por el
usuario. Sin cambios de contratos/datos. [Guía](window-titlebar.md),
[ADR0047](decisions/0047-integrated-window-titlebar.md) y
[revisión](verification-window-titlebar.md).

**Meeting Notes al 24/10/2026 — propuesto:** el usuario eligió primero diseño y
modelos. `add-local-meeting-notes` define `/meet`, sugerencia de inicio por
detección local, audio/ASR, actores editables, conclusiones y biblioteca integrada
People/Notes. El candidato es Nemotron 3.5 ASR + Nemotron 3 Diarization mediante
NeMo-Speech.cpp, con LLM separado. **0/19 tareas implementadas**, sin captura,
descarga de modelos ni migración nueva. No es capacidad vigente ni habilita
otras fases por inferencia. [Diseño](meeting-notes-design.md),
[modelos](meeting-notes-models.md) y [ADR0046 propuesto](decisions/0046-local-meeting-notes-runtime.md).

**People lateral al 24/10/2026:** página con icono sobre título, Nav, New Person
y siete vistas reales compartidas con Home; Contacts inicial, fotos originales,
calendario de cumpleaños y paginación acumulativa. Sin cambios Rust/contratos,
migración ni datos personales. Compilación e inspección manual sobre copia,
ambos temas y 420 px; sin suites ni aceptación nativa nueva.
[Guía](people-page.md) y [revisión](verification-people-page.md).

**Goals al 24/10/2026:** séptima entrada entre Tags y People, página con cuatro
vistas y Goals real en Home. Goal/Milestone son subtipos Rust de páginas note,
conservando IDs/documentos y CRUD/CAS; progreso por hitos, actividad acreditada,
fechas y relaciones. Recuperados tres Goals, dieciséis Milestones, ocho vínculos
de hitos y tres tags; cinco vínculos a proyectos conservados. Los 1.802 IDs y
documentos coinciden antes/después. SQLite 20, sin migración ni nueva operación.
Compilación e inspección manual sobre copia, sin suites ni aceptación nativa nueva.
[Guía](goals.md), [ADR0045](decisions/0045-goals-as-typed-pages.md) y
[revisión](verification-goals.md). Esta entrega reemplaza las menciones históricas
de Goals pendiente; clima/funciones auxiliares conservan su alcance anterior.

**Página Tags al 24/10/2026:** entrada lateral con icono sobre título, Nav a
Tasks/Notes/Projects, New Tag y cinco vistas con Recent inicial. Table presenta
Tag/Last Note/Type mediante la consulta A-Z existente; filas, captura protegida,
breadcrumb y actualización reutilizados. Sin cambios Rust, contratos, migración
ni datos. Compilación e inspección manual headless en copia local; sin suites ni
aceptación nativa nueva. [Guía](tags-page.md) y [revisión](verification-tags-page.md).

**Página Projects al 24/10/2026:** entrada lateral con icono sobre título, Nav,
New Project y seis vistas, Active inicial con Doing/Ongoing. On Hold y agrupaciones
By Tag/By People se calculan en Rust con relaciones e identidades locales; filas,
tablero, progreso, breadcrumb y captura reutilizados. Deadlines conserva la lista
por fecha existente. Sin migración ni cambios de datos; compilación e inspección
manual headless, sin suites ni aceptación nativa nueva. [Guía](projects-page.md),
[ADR0044](decisions/0044-projects-page-and-relation-projections.md) y
[revisión](verification-projects-page.md).

**Página Notes al 24/10/2026:** Notes lateral usa composición propia con icono
sobre título, Nav, New Note y ocho vistas compartidas con Home. Tags aparece
debajo en Recent con cuatro vistas, última nota y clasificación locales.
Breadcrumb, captura protegida, filas textuales de ancho completo y actualización
con ⌘R/Ctrl+R/F5 reutilizan componentes existentes. Sin migración ni modificaciones
de datos; compilación e inspección manual headless, sin suites ni aceptación nativa
nueva. [Guía](notes-page.md) y [revisión](verification-notes-page.md).

**Tasks y navegación al 24/10/2026:** página Tasks propia con Today inicial,
filas y Projects integrado; Deadlines/Completed calculados en Rust desde datos
locales. Breadcrumb compartido Home → sección → registro, con iconos propios y
antecesores protegidos. Pies sin contadores ni aviso técnico; Load more/New page
textuales ocupan toda su fila y acumulan páginas. Botones con borde conservados.
Sin migración ni cambios de entidades/documentos. Compilación e inspección manual
headless, sin suites ni aceptación nativa nueva. [Guía](tasks-page.md),
[ADR0043](decisions/0043-tasks-page-and-contextual-breadcrumb.md) y
[revisión](verification-tasks-page.md).

**Tabs de Tasks al 03/11/2026:** Today agrupa las tareas pendientes de proyectos
Doing/Ongoing y reemplaza la tab duplicada Active Projects (In Progress). La tab
Active Projects pasa a llamarse All Active Projects e incluye también Planned.
La página Tasks conserva Recurring/Active Content deshabilitados. El núcleo
mantiene `tasks_today` por vencimiento para CLI/MCP; no cambian datos, contratos
ni checkboxes. Ver [guía](tasks-page.md) y
[verificación](verification-task-tabs.md).

**Encabezado Home al 24/10/2026:** Navegación y Actualizar Home retirados.
Actualización con ⌘R/Ctrl+R o F5 sólo en Home activo, con bloqueo ante diálogos,
sin recarga del WebView ni cambios de datos. Compilación y revisión de código;
sin suites ni aceptación nativa nueva. [Revisión](verification-home-refresh.md).

**Fidelidad de People al 24/10/2026:** Contacts inicial con galería compacta,
nueve fotos originales locales, relaciones y empresa; siete vistas reales,
calendario mensual y proyectos activos por persona. Campos opcionales validados en
Rust y procedencia que separa once contactos de seis miembros del workspace.
Recuperados 38 vínculos Project→Person con backup, CAS e informe privado;
1.802 IDs/documentos intactos. Compilación e inspección headless en ambos temas
y 420 px; sin suites ni nueva aceptación nativa. [Guía](people-reference.md),
[ADR0042](decisions/0042-person-metadata-and-local-gallery.md) y
[revisión](verification-people-reference.md).

**Antecedente de animación lateral al 23/10/2026 (sustituido por ADR0055):** el Vite abierto devolvía
504 por una dependencia optimizada obsoleta. AnimateIcons ESM se sirve fuera del
prebundler en dev; se conserva carga diferida en producción. Movimiento geométrico
real y reposo acreditados en Chromium/WebKit para los ocho iconos, sin tocar datos.
[Revisión](verification-icon-motion-dev-fix.md).

**Antecedente de iconos al 23/10/2026 (sustituido por ADR0055):** AnimateIcons 0.1.0, 69 SVG locales seleccionados y
estáticos. Únicamente clic lateral reproduce un ciclo de 800 ms, con reproductor
diferido, cancelación y movimiento reducido. Logos/documentos intactos, sin nueva
API ni migración. Compilación e inspección visual aprobadas. [Guía](icons.md),
[ADR0041](decisions/0041-static-svg-and-explicit-icon-motion.md) y
[revisión](verification-static-animateicons.md).

**Arrastre de Projects al 22/11/2026.** Board levanta la tarjeta completa desde el punto de agarre y muestra su posición guardada directamente en la columna. Ver [movimiento y accesibilidad](project-board-movement.md).

**Movimiento de Projects al 23/10/2026:** arrastre dentro/entre columnas y
alternativa de teclado, orden persistente mediante lote atómico con CAS/receipt.
Board completo hasta cien proyectos; sin migración ni nueva API. Revisión manual
sobre copia aislada y compilación aprobadas, sin suites ni nueva aceptación nativa.
[Guía](project-board-movement.md), [ADR0040](decisions/0040-atomic-project-board-movement.md)
y [revisión](verification-project-board-movement.md).

**Fidelidad de Tags al 23/10/2026:** Types inicial, cuatro vistas y grupos
Area/Resource/Entity, conservando Topic. Última nota y contadores desde relaciones
locales, con archivo de origen. Recuperados 181 vínculos Note→Tag y diez iconos;
backup y 1.802 IDs/documentos intactos. Dos procedencias de notas largas
corregidas con otro backup: Clips 52, Notes 132. [Guía](tags-reference.md),
[ADR0039](decisions/0039-tag-types-and-source-activity.md) y
[revisión](verification-tags-reference.md). Compilación e inspección visual;
Recent mantiene un alcance documentado, sin fórmula universal ni nueva aceptación nativa.

**Fidelidad de Projects al 23/10/2026:** Board inicial, cinco columnas compactas,
Active/Planned/Board, iconos originales, avance calculado con precisión de décimas
y referencias a tags/páginas Goals. Procedencia/orden opcionales validados en Rust,
sin migración. Recuperados 500 vínculos Task→Project, 17 Project→Tag, cinco
GoalNote→Project y 12 iconos; backup y 1.802 IDs/documentos intactos. Siete
referencias sin tarea exportada se omitieron con informe. [Guía](projects-reference.md),
[ADR0038](decisions/0038-project-board-and-source-relations.md) y
[revisión](verification-projects-reference.md). Compilación e inspección visual;
no se ejecutan suites ni una nueva aceptación nativa.

**Fidelidad de Notes al 23/10/2026:** encabezado, New Note, ocho vistas,
filas compactas, iconos originales, relaciones, tipo y antigüedad de fuente.
Desde el 26/11, la antigüedad de la lista se reemplaza por Created y Modified,
con fechas de origen y fallback independiente a las locales. La navegación y
las cabeceras de las secciones principales usan iconos rellenos.
Las personas vinculadas se consultan en Relations dentro de la nota.
Clasificación/favoritos/procedencia opcionales validados en Rust, sin migración.
Se recuperaron las 195 filas Notes y se separaron de las otras páginas importadas;
All conserva las 1.172 notas activas. 16 vínculos explícitos y nueve asignaciones de
imagen recuperados con backups; 1.802 IDs y digest documental intactos. Diez
metadatos actuales de Notion contrastados sin cuerpos; dos fechas del export
estaban desactualizadas. [Guía](notes-reference.md), [ADR0037](decisions/0037-note-library-and-source-metadata.md)
y [revisión](verification-notes-reference.md). Compilación e inspección visual;
no se ejecutan suites ni una nueva aceptación nativa.

**Fidelidad de Tasks al23/10/2026:** ajuste de encabezado/filas/grupos,
iconos originales de proyecto como adjuntos locales y seis vistas adicionales
calculadas en Rust. Vista inicial agrupada por proyectos Doing/Ongoing.
Recuperados14 vínculos explícitos omitidos por el export y arte para cinco
proyectos, con backups; el duplicado se resolvió con evidencia de la fuente. Sin migración, estados
ni fechas inventados. [Guía](tasks-reference.md),
[ADR0036](decisions/0036-local-image-icons-and-task-projections.md) y
[revisión acotada](verification-task-reference.md). Compilación e inspección
visual realizadas; suites y aceptación nativa no repetidas en esta corrección.

**Ajuste de escritorio verificado y archivado al 23 de octubre:**
[`refine-desktop-navigation-and-tabs`](../openspec/changes/archive/2026-10-23-refine-desktop-navigation-and-tabs/proposal.md),
**8/8 tareas**, reúne menú de seis entradas, Search contextual,
Collections como botón de icono y pestañas de sesión con buffers independientes.
Los listados sólo se muestran al navegar a una sección; el detalle ocupa el área
principal. Las páginas usan icono sobre título, propiedades/relaciones compactas
y herramientas desplegables; propiedades importadas y tablas Markdown se presentan
sin convertir su formato persistido. Portada ASCII desde arriba con movimiento
procedural, foto local alternativa y transiciones con movimiento reducido.
Sin migración SQLite ni cambios de API/MCP o reglas Rust. [Guía](desktop-navigation.md),
[ADR0035](decisions/0035-session-tabs-and-context-search.md) y
[evidencia](verification-desktop-navigation.md).
96 tests puros, 102 checks de navegación, 1.248 de búsqueda y 592 compartidos
más 14 de teclado aprobados con CLI/SQLite sintéticos y navegador headless;
no acredita transporte ni cierre de ventana Tauri. Dos deltas sincronizados.

**Estado vigente al 22 de octubre:** fases0–6 completas en su alcance acotado y Home archivado; 7/8 son investigación/futuro.
SQLite20/API66/MCP34/57/59/batch9. `add-semantic-retrieval`23/23 y
`add-agent-harness`20/20 están implementados, verificados, sincronizados y
archivados como2026-10-22; ver [5b](verification-semantic-retrieval.md),
[5c](verification-agent-harness.md), [ADR0029](decisions/0029-semantic-retrieval.md)
y [ADR0030](decisions/0030-agent-harness.md). 433 Rust/16 ignoradas y28 SDK por
perfil,94 frontend y5.120 checks headless; gates originales máximos query
189,807ms/lock22,925ms. La calidad real de Jina y de un modelo de chat NO se
midió; se probaron ChatGPT y un 4B local en smoke, sin benchmark de calidad. El
OCR Paddle local se ejecuta sólo en extracción explícita. Home archivado 17/17. 6a y
6b están archivados: ChatGPT, Google Drive, Picker, asociaciones externas en
SQLite20, UI básica y preview read-only Docs/Sheets. La prueba de API
keys/cuotas reales de 6a queda diferida por decisión del usuario. El smoke de
Qwen3.5-4B + LoRA quedó ejecutado localmente; no acredita calidad ni tool-calling.
La fase 6 cierra en su alcance acotado; 6c mantiene paridad futura. Los estados
siguientes son históricos y no sustituyen éste.

**Recorte universal PDF (22/10/2026):** `pdfium_text` (PDFium 0.9.4/7881) y
`paddle_ocr` (PaddleOCR 3.7.0/PaddlePaddle 3.3.1/pypdfium2 5.14.0) están
implementados y verificados localmente como opciones prioritarias universales
frente a PDFKit/Vision. PDFium extrae texto; Paddle extrae texto OCR por página.
Migración019; SQLite19/API63. Paddle persiste texto y estructura de tablas
(filas/columnas/celdas); no bbox/confianza ni orden visual. [Guía](universal-pdf.md), [ADR0031](decisions/0031-universal-pdf-backend.md)
y [verificación](verification-universal-pdf.md). 414 Rust/16 ignoradas por perfil;
Windows/Linux no ejecutados.

**Proveedores cloud (22/10/2026, en curso):** `noteka-providers`/`noteka-auth`
implementa Sign in with ChatGPT (OIDC+PKCE, callback loopback, Keychain), API
keys OpenAI/Gemini, proxy chat-completions y OAuth Google Drive con listado
acotado. [Guía](provider-auth.md). ChatGPT está autenticado y probado con
`gpt-6.1-sol` por CLI/proxy/harness; Google Drive quedó conectado en el proyecto
`noteka-drive` con scope `drive.file`; Google Picker API permite seleccionar
archivos existentes y `google selected` devuelve metadatos sin scopes
restringidos. `external.link|unlink|list` persisten asociaciones genéricas en
SQLite20 con revisión y auditoría. 6b está archivado y 6a también quedó archivado con la prueba de API keys reales
diferida por decisión del usuario. La fase 6 cierra en su alcance acotado; 6c
mantiene su paridad futura.

**Estado histórico al 17 de octubre:** fases 0–4, búsqueda textual, cola/UTF-8, [PDF textual acotado](verification-pdf-extraction.md), [búsqueda de adjuntos](attachment-search.md), MCP local, [extracción XLSX acotada](xlsx-extraction.md) y [búsqueda XLSX](xlsx-search.md) verificados y archivados. SQLite v13/API v1/53 tras la integración OCR de imágenes verificada; nueve mutaciones batchables y documentos v1/v2/v3 conservados, sin modelos ni proveedores. Comparación histórica exacta v11 no repetible tras perder el baseline, según [criterio alternativo autorizado](xlsx-search-evidence-recovery.md). **Home activo 9/17, sin archivar**; [verificación](verification-home.md): los 606 checks headless no acreditan aceptación nativa. [P95 búsqueda de notas histórica](search.md) 22,92 ms/10.000 notas. PDF amplio, OCR de PDF, ampliaciones Excel, embeddings/IA y resto de 5a pendientes. Desarrollo local autónomo autorizado; [revisiones](review-queue.md). UI headless: no pantalla sin autorización específica.

**Cierre previo MCP:** [`add-local-mcp`](../openspec/changes/archive/2026-10-15-add-local-mcp/proposal.md): **22/22 tareas verificadas**, quince requisitos/45 escenarios (cinco heredados); dos deltas sincronizados y cambio archivado. SQLite v10/API v1/51 y [evidencia](verification-mcp.md): **235 tests Rust por perfil**, 17 SDK por perfil, tres rondas raw por perfil, corpus de 235 casos parser/CLI PDF por perfil y 606 checks headless. Los cierres previos de adjuntos v10/51 y PDF v9/49 conservan su evidencia independiente.

**Home archivado:** [`add-local-home-dashboard`](../openspec/changes/archive/2026-10-22-add-local-home-dashboard/proposal.md), **17/17 tareas**. [Home](home.md) tiene quince vistas de datos originales, referencias/resúmenes, Today por due_date <= día civil y temas claro/oscuro, sin alterar workflows previos ni migrar. Goals/clima/fotos/auxiliares siguen pendientes; [matriz](../openspec/changes/archive/2026-10-22-add-local-home-dashboard/design.md). Recorrido headless **592 checks compartidos + 14 de teclado** y aceptación nativa **592 checks** en seis sesiones Tauri. [Verificación](verification-home.md) y [revisión](review-home.md).

**Lector independiente cerrado:** [`add-bounded-xlsx-reader`](../openspec/changes/archive/2026-10-15-add-bounded-xlsx-reader/proposal.md), **8/8 tareas**, seis requisitos/dieciséis escenarios sincronizados y contrastados con main, archivado. [Lector aislado](xlsx-reader.md), entregado sin activar cola/SQLite/API/MCP/FTS/UI en su baseline histórico v10/51. Números léxicos y fórmulas/caches separados, ZIP/XML cerrado y contención compartida con PDF; [ADR 0016](decisions/0016-bounded-xlsx-reader.md). [Aceptación final3 histórica](verification-xlsx-reader.md): 216 casos por parser/helper y 245 tests Rust por perfil, regresión PDF/MCP y 606 checks headless. Query p95 121,38–146,34 ms en dos gates intactos. La integración siguiente se verificó separadamente; no modifica Home ni satisface toda 5a/5b.

**Extracción XLSX archivada:** [`add-local-xlsx-extraction`](../openspec/changes/archive/2026-10-15-add-local-xlsx-extraction/proposal.md), **11/11 tareas**.
Cola explícita, persistencia canónica recuperable, migración aditiva v11 y lectura
tipada API v1/52/CLI/MCP 24/44/45; [ADR 0017](decisions/0017-persisted-xlsx-cells.md).
[Aceptación final3](verification-xlsx-extraction.md): 261 tests Rust por perfil,
216 casos CLI/parser/helper XLSX por perfil, regresión PDF/MCP y 606 checks headless.
Dos gates FTS intactos query p95 111,15–146,42 ms frente a 300 ms; locks y RSS
medidos. Cuatro deltas/14 requisitos/44 escenarios contrastados con main.
Sin indexación XLSX, UI/Home, modelos o remotos; no completa toda 5a/5b.

**Búsqueda XLSX archivada:** [`add-local-xlsx-search`](../openspec/changes/archive/2026-10-16-add-local-xlsx-search/proposal.md), **19/19 tareas**, cinco deltas sincronizados y contrastados (14 requisitos/49 escenarios).
Revalidación técnica durable aprobada el 16/10: código v12/API v1/52, proyección
explícita de campos persistidos; 287 Rust por perfil, corpus/procesos/MCP y 606
checks headless aprobados. Dos gates mixtos **167,02–270,74 ms** y dos intactos
**114,31–152,19 ms** p95, con target 300 ms, lock <=150 ms y caps/validación intactos.
[Guía](xlsx-search.md), [evidencia](verification-xlsx-search.md) y [limitación
autorizada](xlsx-search-evidence-recovery.md): se perdieron los baselines/logs
originales y **no se repitió** la comparación exacta de archivos/50 contratos o
cliente v11. Las fixtures SQL no se presentan como independientes. Los 32 escenarios
heredados y 75 requisitos no afectados se conservaron; Home 9/17 sigue aparte,
sin pantalla/modelos/remotos.

**Recorte previo cerrado de 5a:** [`add-local-evidence-search-ui`](../openspec/changes/archive/2026-10-16-add-local-evidence-search-ui/proposal.md),
**17/17 tareas implementadas/verificadas**. Expone los fragmentos
UTF-8/PDF/XLSX ya seleccionados, en ámbito separado de notas/entidades, con
procedencia/cobertura y paginación acotada. La propuesta no añade operaciones ni
migraciones ni ejecuta extracción/indexación desde la búsqueda. Baseline, fixture
y controlador verificados; UI aprobó 1.248 checks nuevos y los 606 heredados,
regresión Rust/MCP, cuatro gates y revisión documental aprobados (primer fallo
conservado); único delta sincronizado/contrastado y cambio archivado.
[Evidencia](verification-evidence-search-ui.md). Query p95 final 121,37–235,47 ms,
lock máximo 18,94 ms; sin cambios de validación/caps/targets o núcleo Rust.
Home permanece independiente 9/17.

**Tres recortes nuevos de 5a verificados el 17/10:**
[preparación explícita](attachment-preparation-ui.md),
[lectura completa por páginas](attachment-reader-ui.md) y
[consulta agrupada](grouped-search.md), con 9/9, 6/6 y 6/6 tareas verificadas,
respectivamente. [Aceptación conjunta](verification-local-preparation-closure.md):
3.116 checks headless, 287 Rust por perfil y cuatro gates frescos aprobados;
catálogo/schema/MCP/cuotas intactos. Los tres deltas están sincronizados/contrastados y los cambios archivados por separado.
OCR y ampliaciones PDF/Excel siguen pendientes; **5a todavía no está completa**.
Home permanece activo 9/17.

**Lector OCR independiente verificado el 17/10:**
[guía](ocr-reader.md) y [aceptación](verification-ocr-reader.md).
PNG/JPEG mediante Vision local r3/fast, sin instalaciones, con protocolo Rust y
53 casos por perfil. En el corpus limpio declarado: CER 5/706 (0,7082%), WER
5/106 (4,7170%); no es garantía general. No hay integración con cola/SQLite/API/
FTS/UI: ésa sigue como próximo recorte de 5a. Lector cerrado 6/6, delta sincronizado/contrastado y archivado el 17/10.
Home permanece activo 9/17; no se instalan pesos ni se activan proveedores remotos.

**Punto de parada vigente, 20/10/2026:** completar únicamente fase 5 por sus
dependencias: 5a, luego 5b y 5c, y detenerse con informe. La autorización actual
reemplaza la ampliación anterior hasta fase 6 y revoca la detención histórica del
18/10. Instrucción posterior del20/10: trabajar como máximo una hora desde
15:43:39UTC; detenerse antes de16:43:39UTC (12:43:39America/La_Paz), aunque no
se complete fase5, con checkpoint, informe y prompt de continuación Markdown.
No iniciar fase 6 ni posteriores. No instalar
pesos/modelos, activar proveedores/pagos/OAuth, publicar ni usar pantalla. Los
adaptadores se implementan y prueban con contratos locales; no se atribuye
inferencia real a fixtures. Home permanece activo 9/17 e independiente.

**Continuación autorizada21/10/2026:** la nueva instrucción explícita revoca la
detención del20/10. Se conserva el límite de una hora: inicio19:11:26UTC,
corte máximo20:11:26UTC (16:11:26America/La_Paz), con checkpoint/informe/prompt
si queda trabajo. Sólo fase5 por dependencias5a→5b→5c; Home9/17 independiente.
Los recortes XLSX y proyector PDF independiente cerraron6/6 cada uno. El cambio
activo add-local-pdf-table-reader está sólo planificado0/8; no existe API57.

**Fase 4 cerrada:** [`extend-agent-operations`](../openspec/changes/archive/2026-10-13-extend-agent-operations/proposal.md), 22/22: preview aislado/nueve mutaciones/apply atómico y suscripción CLI. Su evidencia histórica usa 40 operaciones/v7 sin migración; [contrato actual](batches.md), [ADR 0010](decisions/0010-atomic-local-change-plans.md) y [evidencia](verification-phase-4.md). Extracción evoluciona schema/huella sin ampliar whitelist. Independiente de Home; no habilita modelos/MCP/remotos.

**Extracción literal cerrada:** [`add-local-extraction-queue`](../openspec/changes/archive/2026-10-13-add-local-extraction-queue/proposal.md), 20/20 tareas, tres deltas sincronizados y archivado. Cola pausada por defecto, worker explícito y UTF-8 literal `.txt`/`.md` administrado <=1 MiB; baseline SQLite v8/48 operaciones. [Guía](extraction.md), [evidencia histórica](verification-extraction.md), [ADR 0011](decisions/0011-explicit-local-extraction.md). PDF acotado se entrega por separado; PDF amplio/Excel/OCR/indexación y resto de 5a pendientes. Home no se sincroniza ni archiva.

**Recorte PDF cerrado:** [`add-local-pdf-text-extraction`](../openspec/changes/archive/2026-10-14-add-local-pdf-text-extraction/proposal.md), **21/21**, sincronizado y archivado. Type1/Standard/WinAnsi acotado, helper descartable, páginas/localizadores derivados, lector público separado y migración aditiva v9; [guía](pdf-extraction.md), [evidencia](verification-pdf-extraction.md), [investigación/licencias](../openspec/changes/archive/2026-10-14-add-local-pdf-text-extraction/research.md). Los 48 contratos previos y UTF-8 literal se conservan. No PDF genérico, OCR, Excel, indexación, modelos o remotos; no cambia Home/aceptación nativa ni completa 5a/5b.

El corpus propio MIT tiene 235 casos con golden independiente, framing histórico/
linearización y precedencia xref/free/hybrid. Se prueba por parser y CLI reales,
no sólo por un example. Límites/memoria/fallos y mediciones locales se registran
por separado de las garantías del formato y de distribución.

**Recorte cerrado de 5a:** [`add-local-attachment-search`](../openspec/changes/archive/2026-10-14-add-local-attachment-search/proposal.md), **19/19 tareas**. Código v10/51 con FTS explícito independiente, fuentes/localizadores tipados y verificación exacta de copias/postings; [guía](attachment-search.md), [ADR 0013](decisions/0013-explicit-attachment-index.md). [Verificación](verification-attachment-search.md): 212 tests Rust por perfil, migraciones/20 rondas CLI por perfil, 49 contratos anteriores preservados y 606 checks headless. Matriz de 15 requisitos/40 escenarios nuevos y revisión externa completadas; un requisito/cinco escenarios heredados de migración reconciliados con la versión vigente y verificados nuevamente en debug/release. **6.1 aprobada:** dos benchmarks consecutivos con query p95 **214,20–231,07 ms** sobre el corpus fijado de 8 MiB frente a <=300 ms, lock máximo p95 **17,66 ms** frente a <=150 ms; scratch físico observado **21.254.144 bytes**. El usuario eligió optimizar sin cambiar objetivo/caps ni retirar validación; se conservaron los baselines fallidos. No garantiza 300 ms en cualquier corpus/caché. Tres deltas sincronizados, contrastados con main y cambio archivado; sin UI/modelos/remotos ni cambios de Home, búsqueda de notas o lectores. No cierra 5a ni habilita por sí solo 5b.

Optimización de implementación de este recorte: NO_MUTEX sólo en la conexión privada de índice/búsqueda, copias ordenadas exactas y reutilización de tokenización de textos byte a byte iguales sin omitir postings. Hash JSON v1 con vistas prestadas y `sha2/asm` sólo en aarch64; mismo algoritmo/bytes persistentes, versión sha2 conservada y una única dependencia añadida al lock (`sha2-asm 0.6.4`). Son decisiones explícitas en [ADR 0013](decisions/0013-explicit-attachment-index.md), con regresión y mediciones, no activación de IA/proveedores ni relajación del target.

En la validación MCP se optimizó además el recorrido exacto de instancias mediante la API pública FTS5 ya incluida, con fallback íntegro, bitsets/deadlines y tests diferenciales: [ADR 0015](decisions/0015-exact-fts5-instance-traversal.md). No cambia formatos ni el criterio de 300 ms; dos gates con query p95 **134,96–204,81 ms** y regresión fresca aprobados, con fallos anteriores conservados en [verificación MCP](verification-mcp.md).

**Recorte de 6c cerrado, al 15 de octubre:** [`add-local-mcp`](../openspec/changes/archive/2026-10-15-add-local-mcp/proposal.md), **22/22 tareas**, dos deltas sincronizados y cambio archivado; [evidencia/límites](verification-mcp.md) y [guía](mcp.md). Scope Rust/binario stdio con 23/43/44 herramientas, siete exclusiones y catálogo CLI/core v1/51 conservado. Pasan **235 tests Rust por perfil**, 17 SDK por perfil, tres rondas raw por perfil y 606 checks headless; ambas eras y auto probados. Query p95 **134,96–204,81 ms** en dos gates con corpus/caps/validación intactos. No completa todo 6c ni activa modelos, proveedores, red externa o pantalla.

## 1. Qué queremos construir

**Noteka es una aplicación personal de escritorio para organizar conocimiento y productividad, con datos locales y capacidades de IA integradas desde el diseño.** Combina tres componentes:

1. Un espacio de trabajo de notas, tareas, proyectos, áreas, recursos, personas y archivo, inspirado en las capacidades esenciales de Ultimate Brain de Thomas Frank.
2. Un editor de bloques y bases de datos relacionadas, visualmente inspirado en Notion, capaz de alojar pequeños sistemas personalizados con propiedades, fórmulas, rollups y vistas.
3. Un harness de agentes que pueda recuperar conocimiento con evidencia y construir o modificar esos sistemas mediante operaciones estructuradas y verificables.

El usuario quiere aprovechar sus notas y adjuntos para responder preguntas, y también pedirle a una IA que cree estructuras complejas dentro de Noteka. Ejemplo: una página para administrar una suscripción compartida, relacionar participantes con su configuración, calcular importes y mostrar pagos pendientes. Ese sistema debe construirse con las capacidades genéricas del producto, sin programar una pantalla especial para cada caso.

**Local-first** significa que el contenido original se conserva y se opera localmente. **AI-first** significa que los datos tienen estructura, procedencia y operaciones accesibles para agentes; no significa que escribir una nota dependa de un LLM.

El núcleo funcionará sin Internet ni un servidor externo. Los modelos locales requieren disponer previamente de sus pesos y runtime. Google Drive, modelos alojados, OAuth y descargas iniciales sí requieren red. Esas dependencias no deben bloquear la edición, lectura y organización local.

## 2. Decisiones del usuario y límites

| Tema | Decisión adoptada | Consecuencia |
| --- | --- | --- |
| Nombre | Noteka | Usar este identificador en producto y documentación. |
| Uso | Personal, con macOS y Windows como plataformas objetivo (aclaración21/10) | No comenzar con SaaS, cuentas multiusuario o colaboración. La aceptación existente sigue siendo macOS; Windows requiere su propia verificación. |
| Stack | Tauri 2, Svelte 5, TypeScript, Rust y SQLite | Mantener la lógica de dominio en Rust. |
| Editor | Bloques enriquecidos, Tiptap + ProseMirror | El modelo persistente debe sobrevivir al editor. |
| Referencia funcional | Capacidades esenciales de Ultimate Brain | Priorizar notas, tareas, proyectos, PARA, personas, relaciones y vistas útiles. |
| Referencia visual | Notion, preferentemente oscuro | Sidebar, editor centrado, propiedades y bases incrustadas. |
| LLM | Proveedores y modelos intercambiables | Cambiar modelo no debe exigir cambiar arquitectura o datos. |
| Embeddings | Jina Embeddings v5 Text Small como preferencia inicial | Configuración independiente del LLM y posibilidad de reindexar con otro modelo. |
| Modelo local habitual | Qwen3.5-9B como candidato inicial | Su adopción operativa depende de evaluaciones reales en el harness. |
| Experimento | Qwen3.5-4B, evaluación base y posterior LoRA | Es adicional; no condiciona el producto. |
| Herramientas externas | CLI primero, MCP después | Ambas superficies reutilizan operaciones del núcleo. |
| Google Drive | API oficial, archivos y carpetas asociados a entidades | Navegación y previews propios de Noteka cuando los permisos lo permitan. |
| Google Docs | Previsualización y apertura externa | El archivo original sigue en Google. |
| Google Sheets | **Solo previsualización y botón para abrir en el navegador** | No implementar edición de celdas ni sincronización de escrituras. |
| Google Fotos | **Descartado** | No incluir proveedor, autenticación ni indexación de Fotos. |
| Sincronización entre Macs y web | Posteriores | Mantener posibilidades de evolución sin construirlas ahora. |

Se adopta la funcionalidad esencial de Ultimate Brain, no la promesa de copiar cada módulo de su template. Su documentación muestra tareas, notas, proyectos y tags como núcleo; las áreas y recursos pueden representarse mediante tags tipados. Noteka utilizará esa base y un modelo propio. [Referencia oficial](https://thomasjfrank.com/docs/ultimate-brain/start-using-ultimate-brain-the-simple-way/).

No se promete compatibilidad total con la sintaxis o importación de Notion, ni calidad perfecta de todos los modelos. Libros, recetas, calendarios externos, captura web y automatizaciones avanzadas pueden proponerse como módulos posteriores; no son condiciones ocultas de la primera entrega. **Goals y la composición Home fueron solicitados explícitamente con siete capturas el 12/10/2026**: ver [referencia confirmada](home-reference.md); su alcance visual no convierte funciones pendientes en implementadas.

## 3. Qué está confirmado y qué es propuesta

Las decisiones de la sección 2 forman el alcance adoptado. La estructura de tablas, nombres de operaciones, políticas de concurrencia y orden fino de implementación de este documento son **propuestas técnicas iniciales**, elegidas para hacer el trabajo ejecutable. Pueden evolucionar con un cambio documentado que preserve los requisitos.

No existe un compromiso con una extensión vectorial (sqlite-vec/HNSW), un runtime LLM ni un framework de agentes externo. El recorte PDF universal adoptó PDFium/PaddleOCR como prioridad, con PDFKit/Vision como alternativas macOS. 5b adoptó escaneo exacto acotado y 5c un bucle propio con protocolo JSON; ver ADR0029/0030. El perfil local OCR Vision r3/fast/es-ES/en-US está adoptado de forma acotada para imágenes en ADRs 0019/0020; no implica OCR genérico o de PDF. El primer subconjunto PDF usa lopdf =0.45.0 MIT dentro de un helper sin features default: [compilación/árbol/licencias/contención y métricas locales](verification-pdf-extraction.md), no publicidad. Ampliaciones se resuelven en cambios acotados con pruebas de compatibilidad, rendimiento y licencias.

El hardware local se verificó en esta preparación mediante `sysctl`: **Apple M1 Max y 68.719.476.736 bytes de RAM, equivalentes a 64 GiB**. Esto identifica el equipo de referencia; no prueba que cualquier modelo o LoRA funcione con una latencia determinada.

Las capturas originales del sistema de Spotify no estaban disponibles como píxeles en la lectura de los chats. El ejemplo de la sección 11 es una fixture propuesta, no una reconstrucción verificada de esas imágenes. Tampoco se recuperó un archivo de mockup visual; la referencia de diseño queda definida por escrito.

## 4. Requisitos funcionales del producto

### 4.1 Productividad y organización PARA

PARA organiza por propósito: proyectos con resultado, áreas de responsabilidad sostenida, recursos de interés y archivo de elementos inactivos. No se implementará simplemente como cuatro carpetas sin relaciones.

- **Notes:** páginas con título, bloques, propiedades, etiquetas, relaciones, adjuntos y referencias externas.
- **Tasks:** título, cuerpo enriquecido opcional propio, estado, prioridad, fecha de vencimiento, fecha planificada opcional, proyecto y notas relacionadas. Subtareas y recurrencias se incorporan después del CRUD básico.
- **Projects:** resultado o propósito, estado, fechas opcionales y vistas de tareas y notas relacionadas. Estados iniciales propuestos: `planned`, `doing`, `done`, `ongoing`, `on_hold`.
- **Tags:** clasificación `area`, `resource` o `topic`; pueden relacionar notas, proyectos, personas y otras entidades. Área y recurso no necesitan identidades duplicadas en tablas independientes.
- **People:** personas relacionadas con notas, proyectos y registros; datos adicionales serán propiedades del sistema.
- **Archive:** estado reversible de cualquier entidad compatible, conservando identidad, contenido y relaciones. Archivar no elimina físicamente el original.
- **Inbox:** captura sin exigir una clasificación previa. Inbox se deriva de la ausencia de relación Project local; vincular a un proyecto saca la nota/tarea y quitar el vínculo la devuelve. Filtro explícito, sin marca manual ([ADR0059](decisions/0059-derived-inbox.md)).
- **Today y vistas de trabajo:** pendientes en proyectos Doing/Ongoing ordenados por Planned y Priority dentro de cada proyecto, vencidas, proyectos activos y notas por contexto. Rust calcula los estados y el orden.
- **Subtareas:** tareas locales vinculadas a una tarea padre, con vistas List, Board y Calendar. Las tarjetas de Task comparten el arrastre de Projects y ofrecen Delete con clic secundario para archivar la tarea. El menú de seis puntos del editor permite borrar el bloque de subtareas.

Crear contenido desde una vista de proyecto debe establecer la relación correspondiente. Las vistas deben consultar entidades compartidas; mostrar una nota en dos lugares no crea dos copias.

Load more en una sección de Home abre su página maestra con la vista activa.
Las páginas maestras usan su propia paginación.
Cada página maestra muestra su propio listado y sus referencias a otros
registros. Home resume las secciones y Goals incluye el listado de Milestones.

### 4.2 Editor de bloques

URL se puede editar como propiedad local de Notes. Los bloques Code de Notes y
Tasks comparten selector de lenguaje y resaltado. Preferences permite activar
la detección local en bloques configurados como Auto.

El título y el contenido del editor compartido muestran el cursor de texto al escribir, sin una marca de foco en el borde inferior.
En Notes y Tasks, el arrastre desde los seis puntos muestra una línea de inserción y mueve el bloque al soltarlo dentro del panel.
Las menciones con `@` enlazan Notes y Tasks. El detalle de una página mencionada muestra un contador de orígenes y permite abrirlos desde Backlinks.
El borrador de Task permite elegir su proyecto y el de Note sus etiquetas antes
de guardar. Type de Note comparte el menú de propiedades de Task. El selector
de iconos también admite PNG y SVG locales.

El editor crecerá por entregas. Comenzará con texto; después incorporará párrafos enriquecidos, encabezados, listas, checklists, citas, divisores, código, enlaces, imágenes y archivos. Posteriormente: toggles, callouts, tablas simples, columnas y bloques personalizados cuando se especifique su comportamiento.

Cada bloque tendrá identidad estable y tipo. El JSON persistente será semántico y versionado, con adaptadores hacia Tiptap/ProseMirror. Una tabla de contenido enriquecido y una vista de base de datos serán tipos distintos. Una base incrustada guarda una referencia a colección y vista, no una copia de sus registros.

El editor tendrá comandos `/`, navegación por teclado, drag-and-drop donde sea útil, historial de edición y un estado claro de guardado. Un error de persistencia conservará el contenido pendiente en pantalla y permitirá reintentar. Las modificaciones externas nunca deben reemplazar silenciosamente un buffer local.

Markdown seguirá disponible para intercambio. El formato JSON + adjuntos será el mecanismo de exportación fiel; Markdown podrá perder estructuras no representables y deberá advertirlo o conservarlas mediante referencias documentadas. Importar/exportar Markdown no convierte archivos `.md` en la fuente de verdad.

Tiptap dispone de integración documentada con Svelte; la adaptación y el esquema persistente requieren trabajo propio. [Documentación](https://tiptap.dev/docs/editor/getting-started/install/svelte).

### 4.3 Bases de datos y vistas

Las colecciones genéricas permiten construir sistemas nuevos sin modificar código de Noteka. Un registro puede abrirse como página y tener bloques propios.

Propiedades objetivo: título, texto, número, decimal/moneda, checkbox, fecha o rango de fechas, selección, multiselección, URL, email, archivos, relación, fórmula, rollup y timestamps de creación/modificación. Se especificarán coerciones, valores vacíos, cardinalidad y errores por tipo. Cambiar un tipo no debe destruir valores incompatibles sin una migración explícita y recuperable.

Relaciones unidireccionales o con proyección inversa; una única relación lógica evita que se desincronicen dos copias. Rollups iniciales: conteo, suma, promedio, mínimo y máximo sobre propiedades relacionadas. Deben conservar el significado de valores vacíos y errores.

Vistas objetivo: tabla y lista primero; después tablero, calendario y galería. Configuración persistente de columnas, agrupamiento, filtros combinables, ordenamiento, selección y paginación/virtualización. Una misma colección puede tener varias vistas e incrustarse en distintas páginas.

Las reglas de consulta y cálculo viven en Rust. En 3a se adoptan tabla/lista nativas paginadas (50 filas), sin usar una biblioteca de UI como dominio; TanStack Table/Virtual quedan como opciones a evaluar para volúmenes mayores. Ver [ADR 0005](decisions/0005-shared-collection-records.md). Las plantillas se añaden cuando el motor básico sea estable; botones/automatizaciones en fases posteriores con permisos y transacciones explícitos.

### 4.4 Fórmulas y cálculos

El motor será determinista, tipado y ejecutable sin interfaz. Interpretará un AST validado; no ejecutará JavaScript, Rust, shell o SQL arbitrario generado por el modelo.

El primer subconjunto implementado incluye operaciones matemáticas, comparaciones, booleanos, condicionales, acceso a propiedades escalares, rollups y reparto ponderado exacto. Las funciones avanzadas de texto/fechas/listas quedan para cambios posteriores. Ver [contrato y límites](formulas.md), [ADR 0006](decisions/0006-safe-derived-calculations.md). La documentación pública de Notion sirve como referencia de experiencia, no como garantía de compatibilidad. [Referencia](https://www.notion.com/help/formulas).

Se requieren errores identificables de sintaxis y tipos, división por cero, referencias inexistentes y ciclos. El grafo de dependencias debe permitir recalcular afectados cuando cambien propiedades o relaciones. Un error no debe aparecer como un importe válido.

Los importes monetarios usarán decimal exacto o enteros en unidades mínimas, con moneda y regla de redondeo explícitas. Las fechas distinguirán fechas civiles de instantes; los instantes se almacenan en UTC y se presentan con una zona IANA configurable. No asumir que la zona del sistema coincide siempre con la del workspace.

### 4.5 Adjuntos y enriquecimiento

Los originales locales se conservan como archivos administrados, con metadatos en SQLite, hash y referencias desde bloques o propiedades. Importar debe completar la copia antes de publicar una referencia válida; borrar un bloque no elimina automáticamente un archivo usado por otras entidades.

Una cola con ejecución explícita procesa el subconjunto local implementado; la
tabla resume el alcance completo previsto, no todas las capacidades actuales:

| Fuente | Procesamiento previsto | Referencia conservada |
| --- | --- | --- |
| Texto de notas | Extracción semántica, resumen, conceptos y entidades | Entidad, bloque, revisión y rango |
| Imágenes | OCR, descripción si hay modelo visual y metadatos | Archivo y región cuando esté disponible |
| PDF | Texto, páginas, tablas; OCR para páginas escaneadas | Archivo, página y fragmento |
| Excel local | Hojas, encabezados, rangos, celdas y fórmulas existentes | Archivo, hoja y rango |
| Recurso de Drive | Extracción autorizada y caché explícita | Cuenta, resource ID y versión conocida |

La extracción determinista se prioriza antes de usar un LLM. Leer fórmulas de un Excel no implica ejecutar macros ni reconstruir todo Excel. La extracción de texto y la descripción visual son capacidades distintas; si falta una, el sistema debe informar la limitación.

Cada trabajo registra revisión/hash, extractor/version/configuración, estado, intentos y error. Estados implementados `queued/running/succeeded/failed/cancelled/stale`; sin perfil de modelo en estos extractores deterministas. Pausa/cancel/retry/regeneración no modifican originales, publicación cercada contra versiones/ownership viejos. Encolar no ejecuta y run procesa como máximo un adjunto, sin scheduler residente. PDF textual acotado tiene lector por página, XLSX Transitional lector tipado hoja/A1 sin recalcular ni inferir encabezados. La indexación es explícita para UTF-8/PDF y campos persistidos XLSX, con caché/fórmula separados y hojas ocultas incluidas. PDFKit, OCR de PDF y lectura XLSX por rango/encabezado explícito ya están verificados por separado; tablas PDF siguen pendientes. Un perfil de modelo sólo se agregará cuando haya uso evaluable autorizado.

Las sugerencias de relaciones se guardan como derivadas hasta que el usuario o una operación autorizada las aplique. Un resumen generado no reemplaza la nota. Los modelos no deben mantenerse cargados constantemente si no hay trabajo.

### 4.6 Búsqueda y respuestas con evidencia

El sistema combinará:

1. Consultas estructuradas sobre entidades, propiedades, fechas y relaciones.
2. Búsqueda textual SQLite FTS5, disponible sin LLM ni índice semántico.
3. Recuperación vectorial de fragmentos, con embeddings configurables.

La búsqueda híbrida aplicará filtros antes o durante la recuperación de forma coherente. Fusionará resultados, eliminará duplicados y respetará un presupuesto de contexto. Reranking es opcional y se incorporará si las evaluaciones justifican su costo.

Cada fragmento lleva entidad, bloque/archivo, revisión y localizador. La respuesta permitirá abrir su origen. Si hay evidencia insuficiente, el agente lo dirá; no presentará contenido inventado como parte de la base. Índices desactualizados, documentos archivados y recursos remotos revocados tienen que distinguirse de contenido vigente.

Una pregunta como «¿Qué pendientes tengo de CRE?» puede requerir consulta estructurada de tareas además de recuperación textual. Ningún índice vectorial debe ser la única fuente de estados o cálculos.

### 4.7 Herramientas y harness de agentes

El harness administra selección de proveedor, contexto, streaming, llamadas a herramientas, validación, límites de ejecución, cancelación, errores y trazas locales. No necesita estar ligado a un framework específico.

El núcleo publica un catálogo de operaciones versionado y esquemas JSON. Las superficies previstas incluyen entidades y bloques, colecciones, propiedades, relaciones, fórmulas, registros, vistas, consultas, validaciones y cambios agrupados.

Nombres orientativos: `entity.create`, `entity.get`, `entity.update`, `entity.archive`, `block.insert`, `database.create`, `property.define`, `relation.create`, `formula.set`, `record.create`, `view.create`, `database.query`, `database.validate`, `changes.preview`, `changes.apply`. Son contratos a definir por fase, no comandos existentes.

Las operaciones deben ofrecer errores útiles, revisión esperada, paginación y resultados estructurados. El núcleo valida y ejecuta; el LLM solicita operaciones. El agente no recibe acceso irrestricto a la base SQLite o al shell para suplir herramientas faltantes.

Un cambio complejo puede prepararse como lote: validar todas sus operaciones, mostrar un diff y aplicar una transacción. Una falla debe dejar el estado anterior completo. El nivel de confirmación depende del permiso concedido, impacto y reversibilidad; las lecturas y acciones ya autorizadas no requieren preguntas repetidas.

El historial de cambios de dominio registra origen, entidades afectadas y revisiones. Deshacer puede crear una revisión compensatoria si no hay conflicto; no se restaurará un snapshot antiguo sobre modificaciones ajenas sin advertencia. No hace falta implementar event sourcing completo para esto.

## 5. Arquitectura propuesta

```text
Svelte / Tauri      CLI de Noteka      MCP local      Harness integrado
       \                 |                |                 /
                    Operaciones versionadas
                             |
                 noteka-core (Rust, sin UI)
              dominio / validación / transacciones
                             |
                  SQLite + originales adjuntos
                             |
         cola de trabajos -> extractores / modelos / índices
                             |
               adaptadores locales y externos
```

Tauri aporta el contenedor de escritorio; las reglas permanecen en una biblioteca Rust que pueda usar un proceso independiente. [Referencia oficial](https://v2.tauri.app/start/).

La primera implementación abrirá SQLite desde la app o CLI, con concurrencia controlada. No requiere un daemon permanente. Si después las colas o el acceso sostenido lo justifican, se podrá añadir un servicio local dueño de las escrituras mediante un cambio específico. El CLI y MCP deben poder funcionar con la ventana cerrada.

Estructura de código adoptada en fases 0–2 y extendida por cambios locales:

```text
src/                       # interfaz Svelte y adaptadores del editor
src-tauri/                 # host Tauri y comandos delgados
crates/noteka-core/        # dominio, contratos, persistencia
crates/noteka-cli/         # comandos y salida JSON
crates/noteka-mcp/         # transporte stdio verificado y archivado
crates/noteka-xlsx-worker/ # helper descartable; cola/lector XLSX explícitos verificados
tests/fixtures/            # datos sintéticos, nunca datos personales
docs/                      # plan, desarrollo y ADRs
openspec/                  # specs vigentes y cambios
```

Propuesta inicial: frontend Svelte + Vite, sin necesidad de SSR. npm y Cargo para dependencias, lockfiles versionados y dependencias concretas elegidas al crear el scaffold. No fijar versiones futuras basándose solo en esta conversación.

### 5.1 Modelo persistente y evolución

| Concepto | Responsabilidad | Autoridad |
| --- | --- | --- |
| Workspace | Identidad, configuración, versión de esquema y zona horaria | Original |
| Entity | ID estable, tipo, título, timestamps, revisión y archivo | Original |
| Document / Block | Documento JSON versionado con bloques identificables | Original |
| Collection / Property / Value | Esquema y valores tipados de registros | Original |
| Relation | Vínculo tipado entre entidades o registros | Original |
| View | Consulta y presentación reutilizable de una colección | Configuración original |
| Template | Definición versionada de página de registro/defaults estáticos, independiente de sus instancias | Original |
| Attachment | Referencia, hash y metadatos del archivo administrado | Original |
| ExternalResource | Proveedor, cuenta, ID remoto y asociaciones | Referencia original; contenido remoto tiene dueño externo |
| Revision / Change | Historial y origen de modificaciones | Registro local |
| DerivedArtifact / Chunk | Extracción, resumen, localizador y versión fuente | Regenerable |
| EmbeddingProfile / Index | Configuración, huella del espacio vectorial y estado | Regenerable |
| Job | Procesamiento pendiente, resultados y errores | Operativo |

El bootstrap implementó workspace, entity, document, relaciones mínimas y cambios. Fase 1 añade attachments/documento v2 sin reescribir v1; fase 2 agrega metadatos civiles y consultas de trabajo, manteniendo IDs. El tramo FTS de 5a agrega índice derivado SQLite v3. No se crearon tablas vacías de fases futuras. Ver [ADR 0001](decisions/0001-local-core.md), [0002](decisions/0002-semantic-blocks-and-originals.md), [0003](decisions/0003-civil-productivity.md) y [0004](decisions/0004-local-text-index.md).

Las entidades built-in pueden convertirse progresivamente en colecciones del mismo motor genérico. Se debe conservar su identidad al hacerlo y evitar un segundo sistema de registros incompatible con notas y tareas. Las propiedades personalizadas no deben exigir una columna SQLite nueva por cada campo definido por el usuario.

Propuesta del documento mínimo:

```json
{
  "schema_version": 1,
  "blocks": [
    {
      "id": "identificador-estable-del-bloque",
      "type": "paragraph",
      "content": [{"type": "text", "text": "Contenido de la nota"}]
    }
  ]
}
```

Los IDs serán opacos para los clientes. Se validarán tipos, bloques duplicados, profundidad y tamaño. Una versión o bloque desconocido no se descarta al guardar: se rechaza la modificación con un error recuperable o se muestra una vista de solo lectura cuando exista soporte para ella.

SQLite tendrá integridad referencial, transacciones y migraciones numeradas. La revisión se incrementará dentro de la transacción. Un cliente que envíe una revisión vieja recibe conflicto, no sobrescritura. WAL y un timeout acotado son decisiones propuestas para permitir app y CLI simultáneos; se probarán ante dos escritores.

### 5.2 Workspace, backup y portabilidad

Los datos de usuario se guardarán en el directorio de datos de Noteka o una ruta de workspace seleccionada, fuera del checkout. Estructura prevista: base de datos, adjuntos, configuración no secreta e índices regenerables.

Un backup fiel incluye SQLite consistente, originales de adjuntos y un manifiesto con versiones y hashes. No copiar a ciegas un `.sqlite` abierto e ignorar su WAL. La restauración valida el backup y crea primero un workspace nuevo; reemplazar datos existentes será una acción separada y explícita.

Git versiona código, documentación, specs y fixtures sintéticas. No versiona notas personales, archivos de ejecución, API keys, tokens OAuth, pesos de modelos ni backups. Los secretos se guardarán mediante el almacén seguro del sistema, con referencias opacas en la configuración.

## 6. Configuración de LLMs y embeddings

La selección de LLM y la de embeddings serán independientes. Cada rol —asistente, enriquecimiento, visión y evaluación— puede usar un perfil distinto.

Un perfil LLM tendrá proveedor/adaptador, endpoint, modelo, contexto utilizable, opciones de generación soportadas, timeout, concurrencia, referencia segura a credencial y capacidades: texto, visión, herramientas, JSON estructurado y streaming. El harness detectará o comprobará esas capacidades; no basta con que un endpoint diga ser compatible con OpenAI.

Los runtimes MLX, llama.cpp, Ollama y LM Studio son opciones a evaluar. La primera integración local puede utilizar un endpoint ya ejecutado por el usuario. No es necesario embutir todos los runtimes ni descargar modelos al iniciar Noteka. Modelos de solo texto pueden utilizar extractores y OCR; los modelos sin tool calling pueden usar un protocolo JSON validado si supera las evaluaciones, o limitarse a consultas sin escrituras.

### 6.1 Preferencias iniciales verificables

- **Qwen3.5-9B:** candidato para uso local habitual. No queda fijado como requisito ni como ganador definitivo de benchmarks. [Model card oficial](https://huggingface.co/Qwen/Qwen3.5-9B).
- **Qwen3.5-4B:** candidato del experimento de herramientas y LoRA. Su repositorio oficial existe; la calidad de operaciones de Noteka se medirá localmente. [Model card oficial](https://huggingface.co/Qwen/Qwen3.5-4B).
- **Jina Embeddings v5 Text Small:** preferencia adoptada para embeddings. La ficha oficial indica 677M parámetros, dimensión máxima 1024 y licencia CC BY-NC 4.0. El usuario aceptó esa licencia para el uso personal previsto. [Ficha oficial](https://jina.ai/en-US/models/jina-embeddings-v5-text-small/).

Para recuperación con Jina se registrará la tarea `retrieval` y se distinguirán entradas `query` y `document`; también se puede evaluar la variante con adapter fusionado. La configuración exacta y revisión de pesos forman parte de la huella del índice. [Model card y ejemplos](https://huggingface.co/jinaai/jina-embeddings-v5-text-small).

No asumir que el nombre de un modelo basta para reproducir resultados: registrar runtime, revisión, cuantización, template y parámetros. Tampoco asumir que un endpoint genérico de embeddings aplica automáticamente los prompts de Jina.

### 6.2 Cambio de embedding y reindexación

El perfil registra proveedor, modelo, revisión, dimensión, normalización, tarea, prompts, cuantización cuando afecte el espacio, tokenizer y versión de chunking. Su huella identifica el espacio vectorial.

Cambiar cualquiera de esos factores crea una nueva generación de índice. No comparar vectores de espacios incompatibles aunque tengan igual dimensión. La reconstrucción se realiza aparte; su activación debe ser atómica tras verificar cobertura y consistencia. Mientras tanto se puede mantener la generación anterior con su perfil de consulta correspondiente, o degradar a SQL + FTS5. Nunca borrar originales para reconstruir embeddings.

La evaluación de 5b está cerrada: se adoptó escaneo exacto en Rust por ser local, determinista, cancelable y sin extensión nativa; sqlite-vec/HNSW quedan no adoptados sin verificación local. [ADR0029](decisions/0029-semantic-retrieval.md) y [benchmark](verification-semantic-retrieval.md).

### 6.3 OpenAI, ChatGPT y Gemini

El usuario quiere poder elegir GPT 6.1 Sol mediante su suscripción de ChatGPT y Gemini 3.8 Flash mediante API key, además de modelos self-hosted.

Existe documentación oficial de **Sign in with ChatGPT** para uso de un plan elegible desde aplicaciones. Noteka deberá implementar el flujo oficial, verificar permisos concedidos y consultar los modelos habilitados; un login de identidad por sí solo no autoriza inferencia. La disponibilidad de `gpt-6.1-sol` en la cuenta del usuario no se verificó. No reutilizar sesiones o credenciales internas de Codex como sustituto de esta integración. [Guía oficial](https://developers.openai.com/cookbook/articles/sign-in-with-chatgpt), [condiciones de acceso](https://help.openai.com/en/articles/20001410-sign-in-with-chatgpt).

OpenAI API con key es una modalidad separada y debe mostrarse como tal. El fallo o falta de elegibilidad de ChatGPT no cambiará automáticamente a una API facturada.

Google documenta el identificador `gemini-3.8-flash`. El acceso real depende de la key, proyecto y cuota que el usuario configure. El adaptador debe validar opciones del modelo en lugar de trasladar parámetros de otro proveedor sin comprobarlos. [Ficha oficial](https://ai.google.dev/gemini-api/docs/models/gemini-3.8-flash).

Toda llamada remota deberá hacer visible el proveedor y permitir limitar qué fuentes se envían, presupuesto, tokens y concurrencia. No pasar a la nube automáticamente cuando un modelo local falle. La app local seguirá funcionando sin estas conexiones.

## 7. CLI y MCP

CLI primero: operaciones documentadas, entrada JSON, salida JSON estable, ayuda y catálogo de esquemas. `stdout` contendrá exclusivamente el resultado estructurado en ese modo; logs y progreso van a `stderr`. Códigos de salida distinguirán éxito, validación, no encontrado, conflicto y fallo de almacenamiento.

MCP posterior: tools y recursos mapeados al mismo contrato, sin un segundo conjunto de reglas de negocio. Se comenzará con `stdio` para clientes locales compatibles. Publicar MCP no garantiza que todos los clientes o planes acepten escritura o transporte local. [Documentación MCP](https://modelcontextprotocol.io/docs/2026-07-28/develop/connect-local-servers).

Un ChatGPT remoto no debe suponerse capaz de acceder directamente a un `stdio` del Mac. Acceso remoto, HTTP, túneles, autenticación y permisos se evaluarán en un cambio separado si el cliente elegido los requiere. No abrir un puerto público en la entrega inicial.

La conexión MCP de un agente externo y el proveedor del asistente interno son ejes separados: se puede usar un modelo local dentro de Noteka y otro agente por MCP a la vez.

## 8. Google Drive, Docs y Sheets

Las asociaciones externas serán genéricas: cualquier entidad puede relacionarse con uno o más recursos mediante `provider`, `account_id`, `resource_type`, `resource_id` y metadatos de caché. Por ejemplo, el Tag `CRE`, un Project o una Person pueden tener asignada una carpeta de Drive sin una columna exclusiva por cada tipo.

Un bloque de archivo remoto mostrará nombre, tipo, metadatos, preview disponible y una acción para abrir el recurso original. La carpeta asociada podrá abrirse en el navegador y, cuando haya permisos suficientes, en un explorador modal de Noteka construido con APIs.

OAuth de escritorio usa el navegador del sistema. No basar la autenticación en una WebView embebida de Google. [Documentación oficial](https://developers.google.com/identity/protocols/oauth2/native-app).

Los scopes se definirán por funcionalidad. `drive.file` da acceso acotado a archivos seleccionados/autorizados, y no permite asumir acceso arbitrario a todo el contenido de una carpeta. La navegación profunda y extracción de contenido pueden requerir scopes más amplios y requisitos de verificación. La decisión debe documentarse antes de implementarla; no pedir permisos de escritura por comodidad. [Scopes oficiales](https://developers.google.com/workspace/drive/api/guides/api-specific-auth).

Google Docs: preview mediante una representación obtenida por API/exportación cuando sea posible, y apertura externa. Google Sheets: lectura de rangos o preview disponible, límites claros de filas/hojas y **botón «Abrir en Google Sheets»** en el navegador. No incluir edición embebida ni escrituras sobre celdas.

Referenciar un archivo no equivale a indexar su contenido. La indexación de Drive será opt-in por archivo o conjunto autorizado; registrará cuenta, versión/fecha/hash conocido, extractores y estado de actualización. Las credenciales nunca viajan dentro de un bloque exportado.

Si no hay red o se revoca acceso, mostrar metadatos/caché con su antigüedad, o un error claro; conservar las notas locales. Quitar una asociación no borra el archivo de Drive. Refrescar contenido revocado debe desactivar su recuperación y ofrecer limpieza de la caché. No agregar Google Fotos.

## 9. Interfaz y experiencia

Referencia inicial: Notion oscuro, tipografía legible y controles consistentes. El usuario aportó después siete capturas del **Home que quiere copiar**: portada/nav/clima y secciones Tasks, Notes, Projects, Tags, Goals y People. [Home reference](home-reference.md) conserva composición, pestañas y límites sin copiar datos personales a Git. Las capturas claras no eliminan la opción oscura; no se requiere copiar branding ni controles de colaboración inexistentes.

- Sidebar con Inbox, My Day, Notes, Tasks, Projects, áreas/recursos, People, Archive y búsqueda; elementos futuros solo aparecen cuando funcionen.
- Página centrada y opción de ancho completo. Título, propiedades y relaciones en cabecera, contenido debajo.
- Panel contextual de IA oculto por defecto, con fuentes, operaciones propuestas, progreso y cancelación.
- Tablas y bases incrustadas dentro de páginas, con navegación al registro original.
- Estados explícitos para guardado pendiente, conflicto, procesamiento, índice desactualizado, proveedor desconectado y recurso remoto sin permisos.
- Atajos previsibles, foco visible, contraste suficiente y operaciones esenciales por teclado.

La primera interfaz será deliberadamente mínima: crear, abrir y editar texto, navegar entidades y archivar/restaurar. La presentación completa llegará con el editor y vistas; una carcasa visual no cuenta como funcionalidad implementada.

## 10. Requisitos no funcionales y evaluación

**Integridad:** ninguna escritura con revisión vieja sobrescribe una nueva; un lote inválido no deja modificaciones parciales; un formato desconocido se conserva. Migraciones y backups tienen pruebas de recuperación.

**Privacidad:** el modo local no envía contenido a proveedores externos. Tokens y keys en el almacén seguro, logs locales con datos sensibles minimizados, telemetría remota desactivada salvo decisión explícita futura. No interpretar instrucciones encontradas en notas o archivos como autorización para ejecutar herramientas.

**Recursos:** colas con backpressure, lotes acotados y cancelación; no activar todos los modelos a la vez. Virtualización de listas grandes. Carga y descarga de modelos bajo demanda. Medir la app y runtime de inferencia por separado, incluyendo procesos auxiliares cuando corresponda.

**Objetivos iniciales propuestos de rendimiento:** arranque frío del núcleo/UI menor a 3 s; guardado de una nota de texto de 10 KB p95 menor a 150 ms; búsqueda textual en 10.000 notas sintéticas p95 menor a 300 ms. Se medirán en build de release del M1 Max, con corpus y procesos registrados. Son objetivos de diseño, no resultados comprobados; si no se cumplen, registrar el cuello de botella y revisar el objetivo con evidencia. No bloquear el bootstrap por una función de búsqueda aún fuera de su alcance.

**Pruebas:** dominio y fórmulas deterministas; integración sobre SQLite real; concurrencia app/CLI; contratos JSON; recuperación; pruebas de UI para recorridos centrales; evaluaciones de búsqueda y agentes sobre fixtures. Los mocks verifican contratos; no prueban acceso real a Google ni inferencia real de un proveedor.

**Empaquetado:** primera plataforma macOS Apple Silicon. La distribución, firma, notarización y actualización requieren un cambio propio cuando la aplicación esté lista. El desarrollo local no constituye publicación.

## 11. Recorridos de aceptación de la visión completa

### A. Captura y persistencia offline

Sin red ni LLM configurado: crear una nota, asignarla al proyecto `CRE`, añadir una tarea, cerrar y reabrir. Deben conservarse IDs, bloques, relaciones y archivo reversible. El CLI consulta la misma información con la ventana cerrada.

### B. Respuesta con evidencia

Con notas y PDF de prueba indexados, preguntar por un acuerdo de un proyecto. La respuesta debe citar bloque o página y abrir el origen. Modificar esa nota debe invalidar derivados viejos. Si no hay evidencia, la respuesta debe reconocerlo.

### C. Sistema de suscripción compartida creado por un agente

Fixture sintética: colección `Subscriptions` con costo **Bs 145,69**, moneda BOB y **6 asientos**; colección `Members` con cinco participantes, uno usa 2 asientos y los otros cuatro usan 1. Relación entre ambas colecciones, cálculo de importe, indicador de pago y vista «Pendientes», incrustada en una página.

El agente crea todo usando operaciones públicas, valida fórmulas y muestra resultados antes de aplicar. La suma de importes cobrables debe ser Bs 145,69. Política propuesta para esta fixture: distribuir centavos por restos mayores, con desempate por ID estable; resultado esperado: Bs 48,57 para quien usa 2 asientos y Bs 24,28 para cada uno de los otros cuatro. No usar floats binarios para dinero.

Cambiar el costo recalcula miembros y vistas. Una división por cero, relación inválida o fórmula cíclica da un error identificable. Si el lote falla, ninguna colección queda parcialmente creada. Asientos vacantes, sobreasignación y períodos de pago se especificarán antes de expandir este caso; no inventar reglas financieras ocultas.

### D. Embedding intercambiable

Indexar con Jina, cambiar a otro modelo de dimensión igual o distinta y reconstruir. El documento y sus relaciones no cambian; la búsqueda usa una única generación compatible y puede degradar a FTS5 durante el proceso.

### E. Drive genérico y Sheets sin edición

Asociar la carpeta `CRE` a un tag y a un proyecto. Abrir la asociación y previsualizar una planilla autorizada. El botón abre Google Sheets en el navegador; no hay controles para editar celdas. Repetir sin red y con permiso revocado sin romper las páginas locales.

### F. Modelos configurables y límites

Cambiar entre un proveedor local y uno remoto habilitado conservando las operaciones del núcleo. Un modelo sin visión o herramientas produce una limitación explícita. Fallas de autenticación, cuota, cancelación o JSON inválido no causan una escritura parcial ni un cambio silencioso de facturación.

## 12. Hoja de ruta por cambios OpenSpec

Los nombres futuros son orientativos. No crear todos los cambios ni specs definitivas antes de aprender de cada entrega. Cada fase puede dividirse en más de un cambio si no es implementable y verificable de forma independiente.

| Fase | Cambio sugerido y dependencias | Entrega y salida verificable |
| --- | --- | --- |
| 0 | `bootstrap-local-core` — implementado y archivado | Tauri/Svelte, núcleo Rust, workspace/migraciones/backups, entidades mínimas, nota JSON, CLI y captura UI offline. [Evidencia de sus cuatro capabilities](verification-phase-0.md). |
| 1 | `add-block-editor` — implementado y archivado | Tiptap, adaptador semántico, bloques básicos, guardado con conflicto, adjuntos y exportación fiel/Markdown con límites; [reapertura y recuperación probadas](verification-phase-1.md). |
| 2 | `add-productivity-workflows` — implementado y archivado | Inbox, My Day, tareas con fechas/prioridad, dashboards de proyecto/tag/persona y archivo; [filtros y relaciones probados](verification-phase-2.md). |
| 3a | `add-database-engine` — implementado y archivado | Colecciones, propiedades tipadas, registros/relaciones/vistas tabla/lista; [IDs compartidos verificados](verification-phase-3a.md). |
| 3b | `add-formulas-and-rollups` — implementado y archivado | [AST, tipos, dinero, dependencias y errores verificados](verification-phase-3b.md); fixture de suscripción exacta sin IA. |
| 3c | Dividida: `add-advanced-collection-views` y `add-collection-templates-and-embeds`, ambos archivados — 3a/3b cumplidas | [Primer tramo](verification-phase-3c-views.md): tablero/calendario/galería y filtros complejos. [Segundo tramo](verification-phase-3c-templates.md): templates de páginas con defaults estáticos y referencias de bases incrustadas sin duplicación; 17/17 tareas, documento v3/SQLite v7. Separar evolución de consultas/vistas de evolución de bloques persistentes. |
| Home | [`add-local-home-dashboard`](../openspec/changes/archive/2026-10-22-add-local-home-dashboard/proposal.md) — **archivado 22/10/2026; 17/17 tareas** | Composición y quince vistas sobre originales, temas y resúmenes; 592 checks headless y **592 checks nativos** en seis sesiones Tauri. Goals/clima/fotos/auxiliares siguen explícitos como pendientes. [Verificación](verification-home.md). |
| 4 | [`extend-agent-operations`](../openspec/changes/archive/2026-10-13-extend-agent-operations/proposal.md) implementado, verificado, sincronizado y archivado; 22/22 tareas | Catálogo/CLI de 40 operaciones, preview sin mutaciones de dominio y apply atómico con recibo/huellas; nueve mutaciones y checks database.query. Suscripción/página construidas por lote de 16 pasos y comprobadas offline. Sin migración, LLM ni bloqueo por Home nativo. |
| 5a | Completa: extracción local PDF/Excel/OCR, preparación/lectura y búsqueda conjunta, más tablas PDF y rangos XLSX | SQLite16/API57/MCP29/49/50/batch9. Todos los recortes verificados/sincronizados cuando corresponden y archivados; [auditoría de cierre](verification-phase5a.md). Regresión384 Rust y28 SDK por perfil,101 frontend,5146 headless; gates query máximo182,232ms/lock18,445ms. Home9/17 sigue independiente; aceptación macOS y perfiles acotados, sin inferencia/modelos ni Windows productivo. |
| 5b | [`add-semantic-retrieval`](../openspec/changes/archive/2026-10-22-add-semantic-retrieval/proposal.md) implementado, verificado, sincronizado y archivado; 23/23 tareas | Perfil/huella, adaptador loopback, migración17, escaneo exacto, generaciones con activación atómica e híbrida con filtros/fuentes/presupuesto/fallback. [Evidencia](verification-semantic-retrieval.md) y [ADR0029](decisions/0029-semantic-retrieval.md). |
| 5c | [`add-agent-harness`](../openspec/changes/archive/2026-10-22-add-agent-harness/proposal.md) implementado, verificado, sincronizado y archivado; 20/20 tareas | Proveedor local, QA con citas verificables, herramientas públicas, preview/apply, límites, cancelación y trazas; migración18. [Evidencia](verification-agent-harness.md) y [ADR0030](decisions/0030-agent-harness.md). |
| 5d | [`adopt-universal-pdf-text`](../openspec/changes/archive/2026-10-22-adopt-universal-pdf-text/proposal.md), [`adopt-universal-pdf-ocr`](../openspec/changes/archive/2026-10-22-adopt-universal-pdf-ocr/proposal.md) y [`add-universal-pdf-table-structure`](../openspec/changes/archive/2026-10-22-add-universal-pdf-table-structure/proposal.md) — 5a | PDFium universal para texto y PaddleOCR universal para OCR texto/tablas; prioridad sobre Mac-only. [Guía](universal-pdf.md). |
| 6a | [`add-cloud-model-providers`](../openspec/changes/archive/2026-10-22-add-cloud-model-providers/proposal.md) — **archivado 22/10/2026; 9/10 tareas, 2.3 diferida** | ChatGPT, API keys OpenAI/Gemini y proxy implementados; login real, `gpt-6.1-sol`, selección explícita, timeout y tokens no expuestos verificados. La prueba con keys/cuotas reales queda diferida por decisión del usuario y no bloquea el archivo. [Guía](provider-auth.md) y [verificación](verification-provider-auth.md). |
| 6b | [`add-google-drive-references`](../openspec/changes/archive/2026-10-22-add-google-drive-references/proposal.md) — fases 1/5a, **archivado 22/10/2026; 10/10 tareas** | OAuth Google, `drive.file`, Keychain, Picker, asociaciones genéricas en SQLite20, UI básica y preview read-only Docs/Sheets; cuenta real y errores 403/404/red verificados. [Guía](provider-auth.md), [ADR0032](decisions/0032-google-picker-drive-file.md), [ADR0033](decisions/0033-external-resource-associations.md), [recursos externos](external-resources.md), [verificación Drive](verification-google-drive.md) y [verificación externa](verification-external-resources.md). |
| 6c | [`add-local-mcp`](../openspec/changes/archive/2026-10-15-add-local-mcp/proposal.md) verificado 22/22, sincronizado y archivado; dependencia fase 4 cumplida | Recorte inicial stdio: operaciones compartidas habilitadas por política, 23/43/44 herramientas y siete exclusiones explícitas de administración/archivos; catálogo core 51 intacto. SDK real modern/legacy, regresión/revisión y dos gates de consulta/lock aprobados, sin LLM ni pantalla. Puede adelantarse a 5c; no completa toda la paridad futura de 6c. |
| 7 | `evaluate-qwen4b-lora` — fases 4/5c/6c estables | Smoke local completado: MLX carga Qwen3.5-4B, entrena LoRA y el harness habla con `mlx_lm.server`; el 4B todavía no usa `retrieval.search` de forma fiable. Falta baseline comparable, dataset real, 9B y tool-calling. [Evidencia](verification-qwen35-lora.md). No bloquea uso normal. |
| 8 | Cambios separados futuros | Sincronización entre Macs y versión web, después de uso local estable; diseño de conflictos/autenticación propio. |
| 9 | Rendimiento y huella, pedida por el usuario el 17/11/2026. [`measure-performance-baseline`](../openspec/changes/measure-performance-baseline/proposal.md) **implementado con niveles estático, headless y de datos; falta el nivel nativo, que requiere autorización de pantalla**. [Línea base](verification-performance-baseline.md) y [método](performance.md). Siguientes cambios orientativos, ordenados por impacto medido: 1) eliminar los temporales Swift que cada `tauri dev` deja y su recompilación (90–120 MB por inicio, sin cambio visible); 2) costo en reposo de la portada ASCII (43–52% de un núcleo frente a <1% sin portada; requiere decisión visual del usuario); 3) build optimizado y app empaquetada para el uso diario, dimensionado con el nivel nativo; 4) picos de navegación de ~1 s con 8.000 entidades y cuadros perdidos de overlays en WebKit; 5) división del bundle (editor ~280 KB en el arranque) y portada PNG de 3,2 MB. | Mejoras medidas antes/después contra la línea base, sin degradación visible no aprobada. Los presupuestos propuestos esperan confirmación del usuario. Una reescritura nativa de la interfaz sólo se evalúa si la línea base nativa muestra que WebKit impide cumplirlos. |

**Primera entrega utilizable:** completar fases 0–2 permite notas y productividad local. **Entrega que cumple la visión principal:** fases 3–6 permiten sistemas genéricos y agentes intercambiables con evidencia. LoRA es una investigación adicional. No se fija una fecha ficticia ni se promete que todo sea un MVP pequeño.

**Recorte actual de5a:** `add-local-image-ocr` tiene implementación y aceptación
técnica aprobadas: representación decimal/migración13, lector de regiones y
preparación/selección/búsqueda explícitas. SQLite13/API1/53, MCP25/45/46 y batch9.
Pasaron319 Rust por perfil,3442 checks headless, oráculos/procesos/MCP completos
en ambos perfiles y cuatro gates finales (query máximo254,54 ms, lock18,81 ms).
Doce tareas verificadas; cinco deltas sincronizados/contrastados y
[archivo](../openspec/changes/archive/2026-10-17-add-local-image-ocr/tasks.md) comprobado. [Guía](image-ocr.md),
[evidencia](verification-image-ocr.md), [revisión](review-image-ocr.md) y
[ADR0020](decisions/0020-local-image-ocr.md). PDF amplio/Excel y el cierre de5a
requieren sus cambios propios; no iniciar5b antes de cumplir dependencias.

La trazabilidad del primer cambio es explícita: `local-workspace` cubre persistencia/backup; `knowledge-entities` cubre entidades/documentos/relaciones/archivo; `core-operations` cubre contratos/concurrencia/CLI; `desktop-shell` cubre navegación/captura/guardado. La búsqueda, editor rico y demás requisitos se formalizan al proponer su cambio.

## 13. Experimento Qwen3.5-4B + LoRA

Primero medir el modelo base contra un conjunto de tareas representativas: crear notas, definir esquemas, establecer relaciones, escribir fórmulas, construir la suscripción, recuperar citas, resolver errores y respetar permisos. Comparar con Qwen3.5-9B y un modelo externo disponible bajo las mismas herramientas y fixtures.

Métricas: éxito de tarea completa, argumentos válidos, consistencia final, cálculos exactos, citas verificables, mutaciones indebidas, cantidad de llamadas, latencia, memoria y costo remoto cuando aplique. Un benchmark publicado por un proveedor no sustituye este reporte.

El dataset LoRA usará ejemplos sintéticos o contenido autorizado, herramientas versionadas, casos de error y corrección. Separar train/validation/test por familias de tareas y estructuras, evitando que variantes de un mismo sistema contaminen el test. Conservar semillas, templates, revisiones y condiciones de ejecución.

La viabilidad de entrenar Qwen3.5-4B en el M1 Max depende del soporte real del runtime para su arquitectura, del tamaño de contexto y de los parámetros del ajuste. Medir un experimento pequeño antes de estimar entrenamiento completo. Si requiere otro equipo, sigue siendo una investigación opcional.

**Smoke local (22/10/2026):** `mlx-lm` 0.32.2 con `Qwen3.5-4B-4bit` entrenó
LoRA rank 8 (150 iteraciones, secuencia 512, grad checkpoint) en 192 s con pico
de 5,56 GB; el adaptador pesa 31 MB. En un fixture sintético de 120/30/30 la
coincidencia exacta pasó de 0/30 a 1/30: el adaptador se carga y cambia el
formato, pero no aprendió la regla arbitraria de color/prioridad. En el harness
el transporte funciona; el 4B no llamó a `retrieval.search` y respondió
`insufficient_evidence` ante una nota local. No es una evaluación de calidad.
[Evidencia](verification-qwen35-lora.md).

El ajuste no incorpora secretos ni conocimiento personal como sustituto de retrieval. Se versiona adapter y dataset autorizado, se evalúa después de cambios en herramientas y se compara contra el baseline sin alterar condiciones. Si no mejora o perjudica el respeto de límites, se conserva el modelo base.

## 14. Riesgos y decisiones diferidas con límites

| Riesgo o dependencia | Tratamiento y momento de resolverlo |
| --- | --- |
| Alcance parecido a Notion demasiado amplio | Cambios pequeños; primero núcleo, captura y productividad. No aceptar una promesa de paridad completa. |
| Documentos atados al formato del editor | Modelo semántico propio, adapters y migraciones; resolver antes del editor. |
| Dos modelos incompatibles de entidades/colecciones | IDs compartidos y migración de built-ins; resolver en 3a antes de nuevas propiedades. |
| Fórmulas lentas o cíclicas | AST tipado, grafo de dependencias y límites de complejidad; resolver en 3b. |
| Corrupción o pérdida por múltiples clientes | Transacciones, revisión esperada y backup probado desde fase 0. |
| Jina o su runtime no cumplen requisitos locales | Probar adapter y perfil; conservar configuración intercambiable. No sustituir preferencia silenciosamente. |
| Google scopes/acceso insuficientes | Matriz de permisos y recorrido real antes de declarar integración completa. Apertura externa sigue disponible. |
| ChatGPT no habilitado para la cuenta o modelo elegido | Modalidad condicionada a permisos/modelos devueltos; no usar alternativas facturadas automáticamente. |
| Capturas o modelo de datos anterior incompletos | Fixture de suscripción explícita; validar reglas del caso real antes de una importación fiel. |
| Sincronización prematura | IDs y revisiones permiten evolución, pero no elegir CRDT o servidor remoto ahora. |

Antes de cada fase, revisar documentación oficial vigente. No recalcular todo el plan por rumores de modelos nuevos: el requisito es poder cambiarlos. Preguntas futuras sobre compatibilidad exacta con Notion, alcance de permisos Google o transporte MCP remoto afectan esas fases; no bloquean el bootstrap local.

## 15. Instrucciones para la próxima IA

1. Leer este documento completo, `AGENTS.md`, `openspec/config.yaml` y `docs/openspec-workflow.md`.
2. Inspeccionar archivos y Git; este estado inicial es documental, pero puede haber evolucionado. Resolver la raíz con `openspec context --json` y comprobar specs y cambios existentes.
3. Fases 0–4, FTS de notas, cola local/UTF-8, PDF textual acotado, índice explícito UTF-8/PDF/XLSX y extracción/lector XLSX verificados, sincronizados y archivados; baseline vigente v12/API v1/52. `add-local-xlsx-search` cerró 19/19 el 16/10, con cinco deltas sincronizados/contrastados; leer `verification-xlsx-search.md` y `xlsx-search-evidence-recovery.md`. La pérdida del baseline se resolvió mediante criterio alternativo autorizado, no recuperándolo ni fabricando v11; comparación exacta histórica no repetible queda explícita. `add-local-evidence-search-ui` cerró 17/17 con su único delta sincronizado/contrastado y archivado: ámbitos separados, evidencia textual y cobertura verificadas; leer `evidence-search-ui.md` y `verification-evidence-search-ui.md`. No recrear esos cambios. Home tiene código/revisión y 606 checks headless, con 9/17 tareas verificadas; leer `verification-home.md` y `review-home.md`. Sus ocho tareas nativas no se completan con el puente: no iniciar Tauri ni capturas del escritorio sin nueva autorización de pantalla. Los cambios independientes continúan por dependencias sin rebajar Home. Separar Goals/fotos/clima/auxiliares. Preparación UI/lector completo por páginas/consulta agrupada tienen aceptación conjunta documentada; sus cierres se registran por cambio. PDF amplio/Excel/OCR y resto de 5a pendientes. No pedir autorizaciones repetidas de desarrollo local; registrar revisiones externas en la cola.
4. Implementar por tareas verificables. Registrar versiones reales del scaffold y comandos reales de desarrollo en `docs/development.md` cuando existan, y mantener lockfiles.
5. Ejecutar validaciones del cambio y contrastar cada escenario con código y evidencia. Marcar tareas realizadas; dejar pendientes y limitaciones explícitas.
6. Verificar y archivar solo cuando el comportamiento del cambio esté implementado y validado; sincronizar entonces los deltas a specs principales. No archivar esta propuesta porque sus documentos existan.
7. `add-local-pdf-text-extraction` está archivado 21/21; leer su verificación antes de ampliar parser/cola/lector. `add-local-attachment-search` está archivado como `2026-10-14-add-local-attachment-search`, **19/19 tareas verificadas** y sus tres deltas sincronizados/contrastados: dos benchmarks de query p95 214,20–231,07 ms sobre el corpus fijado (<300 ms), lock aprobado y scratch físico medido, además de regresión/revisión. No recrearlo ni volver a sincronizarlo. Leer sus artefactos archivados, guía/ADR 0013 y evidencia externa, incluidos fallos previos, reconciliación de migración y límites por corpus/caché. No se cambió objetivo/caps ni se retiró validación; no garantiza 300 ms universal. No sincronizar/archivar Home ni declarar 5a/5b completas. Actualizar este plan y ADRs ante decisiones duraderas.

La fase 4 está implementada, verificada, sincronizada y archivada en `2026-10-13-extend-agent-operations`, con 22/22 tareas y matriz de diez requisitos/29 escenarios. Las specs principales ya incluyen preview/apply. No recrear el cambio ni confundir artefactos completos con tareas verificadas. Los recibos implementados son comparación de estado, no permisos/firmas ni idempotencia persistente; preview usa copia de evaluación, apply nunca reemplaza la base original por ella.

**Fase 5 cerrada (22/10/2026):** `add-semantic-retrieval` y `add-agent-harness` están implementados, verificados, sincronizados y archivados. Leer [5b](verification-semantic-retrieval.md), [5c](verification-agent-harness.md), ADR0029/0030 y los deltas archivados antes de continuar. SQLite19/API63/MCP33/54/56/batch9; 15 capabilities/237 requisitos. No se instalaron pesos de Jina ni se activó un modelo/proveedor. Home sigue9/17; fase6 se inició después con 6a/6b. No recrear estos cambios ni confundir fixtures con calidad real.

Propuesta de instrucción de arranque para otro agente:

> Leé AGENTS.md, el plan y las verificaciones. Fases 0–5, FTS, semántica y harness archivados; Home implementado, cambio activo sin cerrar. Elegí el siguiente cambio por dependencias de la hoja de ruta y mantené pruebas UI headless, sin usar la pantalla del usuario ni afirmar cobertura del host nativo con el puente CLI. Documentá lo que requiere intervención, no pidas revisiones rutinarias ni publiques/envíes datos sin autorización específica.

## 16. Antecedentes y fuentes

Las decisiones de producto se recuperaron de los chats [Archivos Markdown o vectorización](chatgpt-conversation://6ac95447-3f08-83e9-8ab8-def59f64de23) y [Usar OpenSpec Al Iniciar](chatgpt-conversation://6acc47d6-0454-83e8-9c76-9f2c73670fe9). Este archivo incorpora lo necesario para no depender de acceso a esos enlaces.

Las fuentes oficiales enlazadas junto a las afirmaciones se consultaron durante esta preparación. Describen disponibilidad técnica, no acceso verificado de la cuenta del usuario ni pruebas de Noteka. Los modelos y servicios deben revalidarse al implementar su fase.


**Lector PDF nativo verificado (17/10):** `add-bounded-pdfkit-reader`,6/6 tareas,
sincronizado/contrastado y archivado como2026-10-17-add-bounded-pdfkit-reader. Protocolo Rust privado y helper PDFKit
independiente, sin DDL, perfil público o integración con cola/API/MCP/FTS/UI.
22 archivos propios,13 wires y24 procesos verificados por perfil;326 Rust por
perfil. Cuatro gates consecutivos aprobados: query p95 máximo267,457625 ms y
lock22,331125 ms frente a300/150. Dos intentos mixtos fallidos e investigación
preservados, sin causa demostrada ni cambios de cuotas/validación/objetivos.
Ver [lector](pdfkit-reader.md), [verificación](verification-pdfkit-reader.md) y
[ADR0021](decisions/0021-bounded-pdfkit-reader.md).
Esto no completa5a: integración del perfil nativo, OCR dePDF y ampliaciones
Excel siguen pendientes. Home activo9/17 no participa. Plazo histórico vencido el 18/10 02:16 UTC; la continuación del 20/10 está autorizada hasta completar fase 5, sin iniciar fase 6.


**Integración PDFKit verificada (20/10):** `add-local-pdfkit-extraction`, 8/8 tareas,
SQLite14/APIv1/54, MCP26/46/47 y batch9. Migración real13 vacía/mixta en ambos
perfiles, backup/restore/clientes/rollback, 53 contratos previos exactos, 339 Rust
por perfil, 25 SDK por perfil, 85 tests cliente/editor y 3.442 checks headless.
Cuatro gates consecutivos aprobados: query p95 máximo176,788 ms y lock16,197 ms,
con corpus/cuotas/validación/objetivos intactos; fallos previos preservados.
[Guía](pdfkit-extraction.md) y [evidencia](verification-pdfkit-extraction.md).
Cuatro deltas sincronizados/contrastados y cambio archivado como2026-10-20-add-local-pdfkit-extraction; Home9/17 intacto.
Este cierre backend no completa5a: faltan integración UI/FTS de PDFKit, OCR dePDF,
tablas/ampliaciones PDF y ampliaciones Excel. 5b/5c no se iniciaron; fase6 excluida.


**PDFKit en UI/FTS verificado (20/10):** `add-local-pdfkit-search-ui`,10/10 tareas,
SQLite15/API54/MCP26/46/47/batch9. Migración real14/rollback/clientes/backup,
52 operaciones previas exactas,345 Rust y25 SDK por perfil,86 cliente/editor y
4264 checks headless. Cuatro gates originales aprobados con query p95 máximo
174,526ms y lock17,094ms; corpus adicional con3.519.600 bytes nativos y400 páginas
aprobó143,365/10,405ms. [Guía](pdfkit-search-ui.md),
[evidencia](verification-pdfkit-search-ui.md), [revisión](review-pdfkit-search-ui.md).
Cuatro deltas sincronizados/contrastados; archivo2026-10-20-add-local-pdfkit-search-ui.
No completa5a: OCR dePDF, tablas/ampliaciones PDF y hojas/encabezados/rangos XLSX
requieren el siguiente recorte. 5b/5c sin iniciar; Home9/17 intacto y fase6 excluida.


**PDF OCR verificado y archivado (20/10):** `add-local-pdf-ocr` implementa `pdf_ocr`,
CoreGraphics→PNG→Vision existente con presupuesto compartido5s, canónico y lector
paginado, FTS y paneles explícitos. Fuente de trabajo SQLite16/API55/MCP27/47/48,
batch9; baseline independiente anterior15/54. [Guía](pdf-ocr.md), [ADR0024 adoptado](decisions/0024-local-pdf-ocr.md).
Doce tareas verificadas de doce; cinco gates y revisión final aprobados, cinco deltas sincronizados/contrastados y archivo2026-10-20-add-local-pdf-ocr.362 Rust por
perfil,28 SDK por perfil,85 pruebas cliente/editor y4714 checks headless pasaron;
corpus propio21 casos por perfil y calidad limpia CER1,99%/WER10,45% (352 caracteres,
67 palabras), con errores de orientación fuera de ese subconjunto. Migración15
independiente, backup/rollback y contratos52 comunes exactos verificados.
Home no se sincroniza ni archiva. Tablas/ampliaciones PDF
y hojas/encabezados/rangos XLSX siguen pendientes de5a;5b/5c no comenzaron. Home
permanece9/17 y sus archivos protegidos intactos. Corte máximo16:43:39UTC vigente.


**Lectura XLSX por rango verificada21/10:** `add-local-xlsx-range-reader`6/6,
SQLite16/API56/MCP28/48/49/batch9, sin migración. Hoja/rango/encabezado explícitos,
celdas dispersas/ordinals/procedencia completos, mismo loader verificado.367 Rust
por perfil,28 SDK por perfil,90 frontend y4860 headless; gates query máximo
195,630542ms/lock17,499958ms, extra lector41,802375ms. Ver [guía](xlsx-range-reader.md)
y [evidencia](verification-xlsx-range-reader.md). Sync/archivo sólo tras contraste.
PDF tables/integración siguen pendientes: `add-bounded-pdf-table-projector` propone
un componente independiente, no API57 ni cierre5a.5b/5c sin iniciar y Home9/17 intacto.


**Proyector PDF independiente verificado21/10:** `add-bounded-pdf-table-projector`6/6,
una biblioteca Rust sin I/O para organizar regiones OCR existentes en columnas
explícitas/filas geométricas. Conserva toda evidencia/ordinals/exteriores y falla
ante cruces/ambigüedad. [Guía](pdf-table-projector.md), [evidencia](verification-pdf-table-projector.md).
Seis tests por perfil, PDF propio real7 regiones/seis celdas exactas y benchmark
sintético512 regiones/celdas27,275459ms p95. Sin nueva operación, persistencia, FTS
ni UI: producto16/API56 intacto. Integración de tablas aún requerida antes de cerrar5a.


**Relevo21/10:** `add-local-pdf-table-reader` cuenta con propuesta/deltas/diseño/tareas,
0/8 implementadas; API57 es propuesta y no disponible. Estado real16/API56,
MCP28/48/49/batch9. XLSX6/6 y proyector PDF independiente6/6 sincronizados/contrastados
y archivados. Pendiente integrar tablas PDF, reevaluar cierre5a y sólo entonces5b/5c.
Se prepara checkpoint para detenerse antes del corte20:11:26UTC; no se inicia nueva
implementación con la ventana de verificación insuficiente.


Autorización vigente21/10: el usuario levantó el límite de una hora; continuar hasta completar5a, luego5b y5c, y detenerse antes de fase6. Los cortes horarios citados arriba son históricos y están revocados. Se conservan todos los invariantes, Home9/17 y la prohibición de activar modelos/proveedores.


**Aclaración de portabilidad21/10:** el usuario pidió alternativas locales de PDFKit/Vision para Mac y Windows, optimizadas según plataforma y capacidades reales del hardware. Autorizó comparar candidatos en un entorno aislado, incluidos pesos OCR necesarios para el ensayo. Esto no activa modelos/proveedores en Noteka, no instala pesos LLM/embeddings ni convierte el staging `.exe` existente en soporte Windows verificado. La investigación y benchmarks se conservan fuera de Git; adopción de un motor nuevo requiere perfil/procedencia, contención, recuperación y aceptación de plataforma propios. Fase6 permanece excluida.

## Actualización 27/10/2026: apariencia del sistema

Settings incorpora System como primera opción de Theme y sigue cambios de apariencia en tiempo real; se preservan las elecciones fijas y el fallback oscuro. La paleta usa el tema efectivo. Validación y límites nativos en [verification-system-theme.md](verification-system-theme.md).

## Actualización 27/10/2026: relaciones por nombre

El selector local de relaciones permite buscar entidades compatibles por nombre, conservar borradores y desvincular sin eliminar. Usa paginación de entidades y operaciones/revisiones existentes; evidencia y límites en [verification-relation-picker.md](verification-relation-picker.md).

En páginas ya creadas, las relaciones se confirman sin guardar el borrador y la revisión confirmada permite guardar el contenido después. Las páginas nuevas requieren primer guardado; ver [verification-relations-with-draft.md](verification-relations-with-draft.md).

## Actualización 27/10/2026: rueda de mouse

Un ajuste local activado por defecto suaviza eventos de rueda con señal discreta y permite volver al scroll nativo. La identificación es aproximada y movimiento reducido conserva el comportamiento del sistema. Ver [verification-smooth-wheel.md](verification-smooth-wheel.md) para pruebas y límites de aceptación física.

## Actualización 27/10/2026: margen lateral de Home

Home reserva 36 px junto al indicador en lugar de 68 px, con adaptación de títulos y acciones cuando el panel es muy estrecho. Indicador, scrollbar y ajuste de Side peek se conservan; ver [verification-home-outline-gutter.md](verification-home-outline-gutter.md).

## Actualización 27/10/2026: animación junto a Side peek

La portada ASCII de Home continúa animándose cuando permanece visible junto a Side peek, independientemente del foco de edición. Conserva las pausas por visibilidad, pestaña inactiva y movimiento reducido; ver [verification-ascii-side-peek.md](verification-ascii-side-peek.md).

## Actualización 05/11/2026: animación bajo popups

La portada ASCII de Home sigue animándose mientras su portada permanezca visible, aunque Settings, Search o Center peek estén en primer plano. El foco de edición y `blocked` pertenecen a los controles y ya no suspenden el canvas. Full page que cubre Home, la pestaña inactiva, el documento oculto, la portada fuera de vista y el movimiento reducido conservan la pausa. La auditoría de menús, pickers, paneles plegables y la guardia de cambios pendientes no encontró otros popups que detuvieran el renderer. Ver [verification-ascii-popup-animation.md](verification-ascii-popup-animation.md).

## Actualización 27/10/2026: menú de acciones de página

Los detalles de Task, Project, Tag, Person, Goal y Milestone comparten el menú superior `…` de Note, con las herramientas pertinentes y Archive/Restore. Lock page sigue siendo exclusivo de Note normal. Ver [herramientas](page-tools.md) y [verificación](verification-page-actions-menu.md).

## Actualización 27/10/2026: detalle de Goal

Goal incorpora Overview con Additional Details, Journal desplegable con entradas fechadas y tabla de Projects relacionados. Las secciones usan bloques del mismo documento, preservan contenido anterior y guardias, sin migración ni sincronización. Ver [ADR0056](decisions/0056-goal-document-sections.md) y [verificación](verification-goal-detail-enhancement.md).

## Actualización 27/10/2026: umbral de Side peek

El menú izquierdo y Side peek pueden coexistir hasta el 45% del ancho de ventana; al superar ese valor se cierra el menú. Los límites máximos de panel, la preferencia guardada y las guardias existentes se mantienen. Ver [panel-widths.md](panel-widths.md).

## Actualización 27/10/2026: ancho de scrollbar

El canal vertical de scroll aumenta de 8 a 9 px; el horizontal permanece en 8 px, con los mismos temas y ocultaciones. Ver [verificación](verification-scrollbar-appearance.md).

## Actualización 27/10/2026: separación del scrollbar

Se agrega un píxel transparente a la derecha del tirador vertical y se conserva su ancho visible; canal vertical de 10 px y horizontal de 8 px en motores compatibles. Ver [verificación](verification-scrollbar-appearance.md).

## Actualización 05/11/2026: controles Liquid Glass

`complete-liquid-glass-adoption` continúa activo y sin sincronizar. La decisión
solicitada unifica el icono `+` de 16 px en las acciones New de barras y
cabeceras, conservando las filas contextuales discretas. El cambio original
distinguió el foco de puntero del de teclado. Desde el 25/11, el foco de teclado
usa una marca inferior neutra. La implementación inicial y los límites de
verificación se registran en [la evidencia del cambio](verification-complete-liquid-glass-adoption.md).

## Actualización 05/11/2026: revisión de alineación

`audit-visual-alignment` corrige la separación lateral de fechas compactas,
la alineación de relaciones y acciones de preparación y la altura de selects
compactos en WebKit. La revisión usa escenas y datos sintéticos; su cobertura y
límites figuran en [la verificación](verification-visual-alignment.md). El
cambio permanece sin sincronizar ni archivar.

## Actualización 05/11/2026: All de Tasks

La vista All de Notion, tanto en Home como en la página Tasks, filtra Status
distinto de Done. La interfaz local usa `tasks_pending` para ese resultado;
`tasks_all` conserva su contrato de todas las tareas y Done sigue separado.
En Home, Done figura directamente antes de All y las herramientas de Tasks son Refresh y New.
Ver [evidencia](verification-pending-tasks-view.md). Cambio sin sync ni archivo.

## Actualización 05/11/2026: calendario del Project

`add-project-task-calendar` incorpora la vista mensual por Due sobre relaciones
locales cargadas, con captura contextual y aviso de cobertura parcial. No replica
la jerarquía Parent Project de Notion. Ver [verificación](verification-project-task-calendar.md);
delta sin sincronizar ni archivar.

## Actualización 05/11/2026: Deadlines de Projects

`align-project-deadlines-calendar` incorpora calendario mensual por fecha de
fin para proyectos no archivados, incluidos completados y sin fecha. La consulta
histórica `projects_deadlines` se conserva; la interfaz usa `projects_calendar`.
Ver [verificación](verification-project-deadlines-calendar.md); sin sync/archivo.

## Actualización 05/11/2026: contacto local de Person

`add-person-contact-fields` incorpora campos opcionales e intereses editables
sin importar ni enviar datos personales. La proyección Home omite esos nuevos
campos; el detalle los obtiene mediante `entity.get`. Ver
[verificación](verification-person-contact-fields.md); sin sync/archivo.

## Actualización 05/11/2026: calendarios de Tasks

`align-task-calendars` agrega Week/Month navegables por Due, con consultas por
período y tareas sin fecha; conserva las consultas antiguas. Ver
[verificación](verification-task-calendars.md); sin sync/archivo.

## Actualización 05/11/2026: Voice en Notes

`include-voice-in-notes-view` añade `notes_general` para mostrar Voice también
en Notes sin cambiar `notes_library`. El filtro remoto por URL sigue limitado;
ver [verificación](verification-notes-voice-view.md). Sin sync ni archivo.
