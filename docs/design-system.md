# Design system de Noteka

Guía obligatoria para crear o modificar pantallas. La implementación vigente está
en `src/style.css` y en los componentes de `src/lib/`; este documento define las
decisiones compartidas. Si una pantalla necesita apartarse de ellas, registrá
el motivo en su cambio de OpenSpec y actualizá esta guía junto con el código.

Receta de popups actualizada al **10/11/2026**: el vidrio gris transparente
aprobado en Search es el material compartido de todos los overlays que usaban
vidrio. [Inventario, capturas y verificación](verification-clear-popup-glass.md).
La galería general del 04/11 conserva sus capturas históricas. Esta guía y la
[galería de capturas](design/liquid-glass/README.md) permiten continuar el diseño
sin consultar el chat. Las capturas ilustran el resultado; los tokens y estados
del código son la fuente para implementarlo. Los documentos de verificación
registran pruebas y límites, no recetas alternativas.

## Cómo continuar el diseño con otra IA

1. Leé `AGENTS.md`, [plan](plan-noteka.md), [workflow](openspec-workflow.md), esta
   guía y el cambio OpenSpec correspondiente. No implementes propuestas
   pendientes como si fueran comportamiento vigente.
2. Identificá si el componente es contenido, navegación, campo o superficie
   flotante. Elegí una receta existente de la matriz siguiente; no apliques el
   mismo vidrio elevado a todos los elementos.
3. Revisá el componente dueño en `src/lib/` y las reglas finales de
   [src/style.css](../src/style.css). La hoja conserva reglas base y overrides:
   inspeccioná el estilo calculado, no sólo la primera coincidencia del selector.
4. Reutilizá clases, tokens, iconos y acciones existentes. Cambiá material y
   marco sin reimplementar persistencia, foco, guardias, menús o navegación.
5. Contrastá el resultado con las capturas de ambos temas, verificá los estados
   de esta guía y actualizá documento y galería si cambia una decisión compartida.

Para una IA, la instrucción mínima es: «Aplicá `docs/design-system.md` y su
galería. Reutilizá los tokens `--glass-*` y los componentes existentes; mantené
contenido sólido, vidrio neutro, acciones teñidas con contraste verificado y
fallbacks accesibles. Verificá claro/oscuro, teclado, bloqueo y ancho estrecho».

## Carácter visual

Noteka usa una interfaz de contenido sobria con controles inspirados en vidrio
de macOS. El contenido manda: notas, listas, formularios, tarjetas y editores
mantienen fondos sólidos para leer y escribir. El vidrio se reserva para la
navegación y las superficies que flotan sobre contenido. Los fondos son neutros;
el color primario elegido en Settings identifica iconos y acciones. Los
colores semánticos (error, advertencia, estados de proyectos) conservan su
significado y no se usan como decoración del vidrio.

La ventana Tauri actual es opaca. El material CSS no muestra el escritorio ni
reproduce la refracción de Liquid Glass nativo. No agregues una imagen de fondo
solo para que el vidrio parezca más visible.

## Identidad de aplicación

La marca vigente es una «n» azul de nota adhesiva con la esquina superior derecha
despegada: el área liberada revela el fondo y la solapa clara forma una capa
independiente. Bienvenida y sidebar reutilizan `NotekaMark.svelte`, con geometría
local de `noteka-brand.json`, sin filtros ni animaciones. El sidebar reserva
28 px para el SVG; el nombre usa sans serif del sistema, peso 450 y `--text`.
La marca usa azul fijo `#3183a6`/`#56b1cd` por tema y no sigue el acento personal
de los controles. En contraste aumentado adopta tinta del tema y borde definido.
Los íconos de entidades y navegación conservan sus reglas.

El ícono macOS usa capas de Icon Composer y `Assets.car` nativo; PNG/ICNS/ICO y
favicon conservan la misma geometría. No reproduzcas el vidrio del ícono dentro
del sidebar. Fuentes, comandos y alcance del material en [identidad](brand.md).
Las referencias de identidad actuales se registran en
[verificación de marca](verification-brand.md); el atlas general anterior
conserva la identidad `n.` de su fecha de captura.

## Superficies y tokens

`src/style.css` define `--bg`, `--surface`, `--text`, `--muted`, `--border`,
`--accent`, `--keyboard-focus-ink` y `--selected` por tema. El acento personalizado se calcula
en `src/lib/primary-color.ts`. Para overlays, reutilizá `--glass-overlay-surface`,
`--glass-overlay-sheen`, `--glass-overlay-filter`, `--glass-overlay-text` y
`--glass-overlay-muted`. Las migas usan `--glass-breadcrumb-surface`, `--glass-breadcrumb-rim`,
`--glass-breadcrumb-sheen`, `--glass-stroke` y `--glass-blur`. La navegación
comparte la óptica de `--glass-sidebar-*` con las variantes `--glass-nav-*`,
`--glass-crumb-shadow` y `--glass-action-*`. No copies colores
hexadecimales del material a componentes nuevos.

| Nivel | Uso | Tratamiento |
| --- | --- | --- |
| Contenido | Notas, Tasks, Projects, Boards, formularios, tablas y tarjetas | Fondo sólido `--bg` o `--surface`; texto con `--text` y `--muted`. |
| Navegación persistente | Barra superior y sidebar | Gradientes neutros estáticos, borde fino y selección neutra; sin `backdrop-filter` grande. |
| Superficie flotante | Búsqueda, menús, picker, tooltip visible y diálogo pequeño | Vidrio gris `--glass-overlay-*`, borde `--glass-stroke`, sombra exterior e interior; filtro local 6 px si el WebView lo admite. |
| Popup de ajustes | Settings | Mismo material que Search; sidebar y main transparentes, sin velos blancos adicionales; un filtro local mientras está abierto. |
| Side peek | Lectura/edición en paneles | Marco y navegación con acabado neutro; cuerpo documental sólido. |

La barra de formato abierta del editor usa el tratamiento estático de
navegación; las herramientas de selección y los menús de bloques flotantes usan
el material de overlay.

Search, Settings, confirmaciones, Move project, menús, pickers, herramientas
flotantes, popovers del editor, Due y tooltips de herramientas comparten
`--glass-overlay-surface` (blanco suave `#eeeeeead` claro / `#202020a8` oscuro),
`--glass-overlay-sheen` y `--glass-overlay-filter`:
`blur(6px) saturate(1.15)`. El desenfoque corto conserva las formas reales
detrás. Los hijos de Search y Settings son transparentes, sin películas blancas
adicionales. Los diálogos `.glass-popup` conservan borde luminoso al 80% y
reflejo interior al 45%; los menús `.glass-menu` mantienen su marco al 60%/35%.
El ajuste posterior del 10/11 aclara el tinte de `#c2c2c2` a `#eeeeee` por
pedido del usuario: los blancos deben sentirse luminosos, sin una película
gris oscura. Conserva el mismo alfa al 68%, blur y transmisión de las formas;
no agrega una capa blanca opaca ni cambia la receta del tema oscuro.
Las [capturas del ajuste de luminosidad](verification-clear-popup-glass.md#ajuste-de-luminosidad)
son la referencia más reciente del tema claro.

La tinta compartida es `--glass-overlay-text` (`#171717`/`#fafafa`) y
`--glass-overlay-muted` (`#1b1b1b`/`#f7f7f7`); campos transparentes heredan la
principal. Placeholders y atajos `kbd` conservan tinta legible y opacidad 1,
sin la atenuación genérica de los atajos de página. La selección de Search usa
sheen de campo y tinte neutro de navegación. Due aplica la tinta al padre de material y contenido, que son
hermanos. Hoy sin seleccionar mantiene un contorno de acento y tinta legible;
el día elegido conserva fondo/tinta de acento. El enlace Load more de relaciones
usa tinta legible y subrayado de acento. Errores destructivos/de formulario y
avisos de Settings conservan sus fondos semánticos sólidos locales.
Las acciones primarias planas dentro de overlays, como Done del selector de
iconos, usan `--glass-action-tint` y texto blanco para conservar contraste;
no toman el acento crudo como fondo.

Los hijos no agregan filtros. El material se aplica sólo a popups abiertos,
incluida la capa decorativa de su transición, sin cambiar geometría, anclaje,
foco u operaciones. No se extiende a contenido documental ni a navegación
persistente. `--glass-surface` sigue reservado a marcos estáticos que ya lo
usaban. Se retiran los tokens exclusivos Search/confirmación y los velos
`--glass-popup-navigation`/`--glass-popup-content`: no reintroducirlos como
recetas alternativas. La transmisión y el contraste se verifican sobre píxeles
compuestos. Mediciones históricas de CPU o de otros materiales no acreditan
éste. Ver [inventario y evidencia actual](verification-clear-popup-glass.md) y
el [primer ajuste de Search](verification-search-clear-glass.md).
Con transparencia reducida o
contraste aumentado, paneles y capas vuelven a superficies sólidas sin reflejos
ni filtros. Search y Settings se abren como diálogos modales; en Search, el
clic en el backdrop la cierra y los clics dentro del panel no. Mientras
cualquiera está abierto sobre Home, la portada ASCII sigue animando; `blocked`
desactiva los controles del fondo, no el canvas. Center peek tampoco la pausa
mientras la portada permanezca visible: sólo la cobertura completa de Full page,
la pestaña inactiva, el documento oculto o la portada fuera de vista suspenden
el render. La portada ASCII comparte el fondo de Home
para evitar una línea de color al terminar el canvas; la portada fotográfica
conserva su propia imagen. En la variante koi, las manchas de protagonistas y
secundarios usan el color primario vigente: tono del acento y saturación
reducida a la mitad, con extremos de luminosidad contenidos por tema; aletas, cola, ojos y
brillos conservan el segundo tono neutro. El valor se lee de `--primary-color`
y un cambio en Settings repinta la portada sin datos ni preferencias nuevas.
Tiburones y medusas no siguen el acento.

Los campos Search de ambos popups repiten `--glass-field-*` del acceso lateral:
cápsula de 32 px, borde fino, padding único, fuente de 13 px a peso 400 y
reflejos interiores, con anillo exterior al enfocar. El placeholder es Search;
los nombres accesibles específicos y la semántica del combobox se conservan.
La tinta neutra se adapta a la superficie del popup para lectura y los cierres
se integran como botones circulares. Settings usa la misma cápsula en su
búsqueda, selección de navegación con marco del sidebar y cierre circular.

La guardia de cambios pendientes usa `.glass-popup` con el mismo material
`--glass-overlay-*`, sin un tinte denso independiente. Cancel/Discard son cápsulas neutras
`.glass-secondary`; Save and continue y Save/Retry de cabecera usan
`.glass-action.primary`, con los tokens de New, texto/atajo blancos, borde al
75% y reflejo al 50%. Guardado conserva 28 px mínimos en cabecera y 36 px en
la guardia; en ancho estrecho los secundarios comparten fila y la confirmación
ocupa la siguiente. El estado Unsaved changes conserva su señal semántica.
El backdrop de la guardia no resuelve la decisión: Cancel/Escape, Discard y
Save mantienen sus operaciones. Los fallbacks retiran reflejos/filtros y usan
tinte primario o neutro sólido con foco visible.

Los menús de página/apertura/bloques, iconos, relaciones y paneles flotantes
PageTools usan `.glass-menu`: radio compartido de 14 px, borde anular del
sidebar al 60%, reflejo interior al 35% y `--glass-menu-shadow`. La clase define
el material; el componente dueño conserva posición, foco, scroll y cierre.
Los paneles PageTools en el flujo de la página conservan su tratamiento propio.
El desenfoque local compartido de 6 px queda en la superficie abierta. Con transparencia
reducida o contraste aumentado, el marco es sólido, con borde definido y sin
reflejos, sombras ni filtros.

Los breadcrumbs no llevan una barra opaca propia ni reservan una fila: la barra
flota sobre el contenedor de scroll de Home y de las vistas de sección, de modo
que el contenido pasa por debajo de las cápsulas. Las migas navegables son
botones; la miga actual conserva `aria-current="page"` y no se convierte en un
control sin acción. Las cápsulas usan vidrio claro: tinte neutro mínimo, brillo
superior y desenfoque local corto de 3 px. Comparten el borde direccional del
sidebar al 25% de opacidad y su reflejo interior al 30%, con sombra corta; su
contorno es más tenue que el de las selecciones de navegación. Con
contraste aumentado se restituye un borde sólido para mantener la legibilidad. La portada ASCII admite una
cápsula un paso más transparente; la fotográfica usa el vidrio claro general.
El desenfoque y el ajuste de contraste se limitan a cada cápsula; con menor
transparencia o mayor contraste se usa un fondo sólido. El texto conserva una
sombra local para separarse del contenido que pasa por debajo. El contraste se
garantiza sobre el fondo de página medido; sobre contenido claro u oscuro en
movimiento el contraste local puede bajar, y la preferencia de transparencia
reducida restituye la superficie sólida. El efecto CSS no desplaza píxeles como
el material nativo. En páginas de detalle, la barra del breadcrumb también es
transparente y sus acciones se agrupan en una cápsula de vidrio local con el
material de overlay para mantener la legibilidad de los controles. Al volver por
una miga anterior, las migas de la derecha se desplazan y se funden en la elegida
con una transición suave; la miga destino hace un pop. Al entrar desde Home a una
sección, la miga de nivel 2 nace desde la miga Home y se desliza hasta su lugar
con la misma transición. Con movimiento reducido la animación se desactiva.

En el sidebar, sólo la sección activa usa la cápsula de vidrio; las demás filas
no llevan fondo persistente y el hover se limita a `--hover`. La cápsula activa
usa `--glass-sidebar-active`, un tinte gris translúcido más presente que el
breadcrumb. El experimento `refine-sidebar-liquid-glass` incorpora
`--glass-sidebar-sheen`, `--glass-sidebar-rim`, `--glass-sidebar-shadow` y
`--glass-sidebar-inner-rim`: reflejos estáticos, un contorno luminoso direccional
de 1 px y una sombra exterior corta con relieve interior. El material es neutro
en ambos temas; el acento permanece en los iconos. No lleva `backdrop-filter`,
porque el fondo del sidebar es estático. Es un indicador único que se desplaza
entre filas con la transición elástica existente; con movimiento reducido el
cambio es inmediato. Con transparencia reducida o contraste aumentado, la
cápsula vuelve a `--hover` sólido con borde `--border`, sin reflejos ni sombras.
El contraste se verifica sobre píxeles compuestos del interior, ocultando sólo
las etiquetas y el diálogo durante la captura de prueba; no sobre el tinte RGBA
aislado. El usuario aceptó este acabado y solicitó extenderlo a los controles
de navegación y creación mediante `extend-liquid-glass-controls`.

La pestaña superior activa comparte el tinte neutro, borde al 65% y reflejo
interior al 60%, con menos sombra que el sidebar. Mantiene 32 px de alto, forma
de cápsula y espacio alrededor dentro del contenedor de tabs para no recortar
el brillo. Las pestañas inactivas conservan una presentación secundaria. Los
controles + y × mantienen tamaño y acción, con fondo circular de vidrio sólo
en hover o foco de teclado. Al presionar, el relieve pasa a una sombra interior
sin desplazar el control ni alterar las transiciones de navegación.

El acceso Search del sidebar usa una cápsula de campo más plana: tokens
`--glass-field-*`, tinte gris neutro, borde fino de 1 px y luces interiores
superior/inferior sin sombra exterior elevada ni blur. Conserva 32 px de alto,
icono, etiqueta, atajo y apertura del buscador; el texto y el atajo usan tinta
neutra legible. Hover refuerza discretamente el tinte y la presión usa sombra
interior. El foco de teclado marca el borde inferior interior del control. En ancho estrecho se oculta el
atajo y la etiqueta conserva truncado; transparencia reducida o contraste alto
restablecen fondo sólido y borde definido, sin reflejos. El control sigue
siendo un botón, no un campo editable dentro del sidebar.

Las tabs de vista de las páginas de sección (Tasks, Notes, Projects, Tags, Goals,
People y Milestones) comparten un único indicador deslizante con una curva
elástica más contenida que la del sidebar. La tab activa no pinta su propio
fondo: el indicador usa el mismo tinte neutro, borde y reflejos que la pestaña
superior activa, con sombra corta; se desplaza y se redimensiona con el ancho
de la nueva tab. El
indicador vive en el toolbar; sigue a la tab activa también cuando la tira
envuelve en varias filas. Las tabs no usan scroll horizontal: si no entran, la
tira envuelve para que ninguna vista quede fuera del área visible. En Home,
la tira de Tasks coloca Done justo antes de All, con Refresh y New como
herramientas. En la página Tasks, `More views` reúne Recurring y Active Content.
El icono de la tab clickeada reproduce el mismo Jelly de un ciclo que el sidebar,
con un wrapper genérico que conserva su figura. Con movimiento reducido el cambio
es inmediato y con transparencia reducida el indicador vuelve a una superficie
sólida.

Las secciones principales usan iconos rellenos en navegación y cabeceras.
Task usa una hoja con un solo renglón y Notes conserva sus dos renglones.
Las figuras conservan el relleno durante Jelly. Checklist usa la lista con checks.
Notes → All comparte el icono de la pestaña Notes.

Las acciones de icono de Tasks, Notes, Projects, Tags, Goals, People y Milestones
se agrupan en `.glass-tool-group`, una cápsula neutra de 32 px con el borde y
reflejos compartidos. El estado de lectura y New quedan fuera del grupo. Los
botones conservan 28 px, nombres accesibles y orden de teclado; hover/foco se
identifican dentro de la cápsula. No apliques blur al grupo: los menús de posición
fija necesitan conservar su bloque contenedor. En ancho estrecho, las acciones
mantienen el ajuste de fila existente.

ASCII/Photo usa una cápsula segmentada, con material de campo en el marco e
indicador neutro deslizante de la misma acción compartida por las vistas. Los
botones conservan `aria-pressed`, elección persistida y foco visible; la cápsula
aparece al pasar el cursor o enfocar. El selector sigue anclado en posición
absoluta a la portada. Movimiento reducido elimina la transición y menor
transparencia/mayor contraste restablecen superficies sólidas.

Las tarjetas de People mantienen foto y datos sobre `--bg` sólido. El marco
comparte el borde direccional al 35% y reflejo interior al 20%, con radio de
16 px en galería/pipeline y 12 px en filas compactas. Hover/foco refuerzan
el marco al 60%/35% y revelan un sheen tenue detrás del contenido, sin blur,
traslación ni cambios de densidad. El foco de teclado se distingue por la marca interior del botón. Se conservan los colores
semánticos de relaciones y la imagen original.

Las relaciones vinculadas usan cápsulas compactas con
`--glass-content-surface`, `--glass-content-sheen` y `--glass-card-shadow`.
Icono/nombre y × son botones independientes; el cierre tiene área circular de
26 px. Los grupos de Relations y los campos de vínculos muestran hasta dos
cápsulas, con elipsis si falta espacio. El botón +N abre un panel de vidrio de hasta 320 px
de alto, con búsqueda local y scroll en la lista de vínculos. Cada fila separa
la apertura del destino de la × de 26 px que lo desvincula. Add conserva
jerarquía secundaria y recibe el foco al cerrar si el contador ya desapareció.
En Related pages el foco vuelve al primer vínculo visible o a Add tag si el grupo quedó vacío.
En páginas bloqueadas la × se deshabilita y se puede navegar a los destinos.
Contraste aumentado y transparencia reducida recuperan las superficies sólidas.

Tag de Note agrupa destinos y edición dentro de un marco de campo de 32 px
con un destino o vacío, con extremos redondeados y chips internos planos.
La lista de destinos envuelve por separado y reserva ancho para la flecha. Los
nombres individuales se truncan con tooltip. Tag de Note y Project de Task
muestran hasta dos destinos y +N en su campo. El campo Tag vacío es un botón.
Type usa el mismo menú de propiedades que Status y Priority. Sus opciones llevan
un icono de categoría de 15 px a la izquierda. La opción activa lleva el
indicador de selección a la derecha. URL usa la cápsula editable y Favorite el
checkbox. El bloqueo conserva el material y opacidad del
marco de Tag/Type; sólo atenúa la tinta de los controles inhabilitados. Los
destinos Tag siguen legibles porque su apertura continúa habilitada.
En Relations de Note, Add project y Add person comparten el botón de texto con
icono de suma. Projects y People usan chips individuales con hasta dos
vínculos visibles, acción para desvincular y acceso +N.
La cabecera de Note reúne bloqueo temporal,
refresco, estado, Save/Retry y menú en una cápsula neutra de esquinas de 18 px,
con borde al 50% y reflejo al 35%. Mantiene el ajuste de fila en paneles
estrechos y no aplica blur al ancestro de menús fixed. Las otras páginas de
detalle conservan su composición. Los fallbacks sólidos retiran sombras y
gradientes sin alterar controles, etiquetas ni guardias.

## Componentes e interacción

### Matriz de implementación

Los valores de alto son los del control, no un permiso para aumentar la fila.
Los radios de cápsula usan `999px`, salvo Tag con `16px` para admitir varias filas.

| Componente | Medida y material | Dueño / patrón |
| --- | --- | --- |
| Selección lateral | Fila 34 px, gap 4 px; tinte sidebar; sin blur | `App.svelte`, `.sidebar-nav-indicator`; un único indicador |
| Pestaña superior | Alto 32 px; tinte nav, selección neutra | `App.svelte`, `.workspace-tab.active`; +/× sólo elevan en hover/foco |
| Breadcrumb | Cápsulas independientes, blur 3 px; sombra corta | `PageBreadcrumb.svelte`; barra transparente sobre scroll |
| Back desde una relación | Cápsula secundaria de 30 px con flecha izquierda debajo de la barra, sobre la portada cuando existe | `WorkspacePane.svelte`, `.glass-secondary`; base opaca sobre la portada para mantener el contraste |
| Vistas de sección y Collections | Indicador ajusta posición y tamaño, también entre filas; la tira envuelve; sin blur | `sliding-tabs.ts`, `.sliding-tabs-indicator`; no duplicar fondo activo |
| Herramientas | Grupo 32 px, botones 28 px; Refresh y, en la página Tasks, More views | `Home*Section.svelte`, `MilestonesPanel.svelte`, `.glass-tool-group` |
| New | Cápsula teñida con texto blanco e ícono `+` de 16 px | `.task-new.primary`; fuera del grupo de herramientas |
| Search lateral | 32 px, fuente 13 px, gap 8 px, padding horizontal 11 px | `.sidebar-search`, botón que abre Search |
| Search en popups | Misma geometría/tipografía; input interior 30 px sin padding extra | `SearchDialog.svelte`, `SettingsDialog.svelte`; cierres 24 px |
| ASCII/Photo | Marco de campo, botones 24 px, indicador nav | `HomePanel.svelte`, acción `slidingTabs`; visible en hover/foco |
| People | Fondo sólido; radio 16 px galería/pipeline, 12 px lista | `HomePersonSection.svelte`, `.person-card` |
| Relaciones y propiedades de lista | Hasta dos valores por grupo o campo | `OverflowButton.svelte`; +N abre la lista completa y su acción de retiro |
| Tag/Type de Note | 32 px con un valor/vacío; marco de campo | `NotePageProperties.svelte`; Tag envuelve lista, Type abre el menú compartido |
| Cabeceras de detalle | Radio 18 px, gap 4 px, padding 2 px 5 px; sin blur | `WorkspacePane.svelte`, `.note-page-actions`; Refresh, estado, guardado y menú |
| Save/Retry | Cápsula teñida, mínimo 28 px en cabecera | `.glass-action.primary`; atajo blanco, estado por separado |
| Menús/pickers | Radio 14 px, material `--glass-overlay-*`, blur local 6 px | `.glass-menu`; PageTools, PeekModeMenu, BlockEditor, IconPicker, RelationPicker |
| Add icon | Icono y texto en un solo botón; Upload image dentro del popup | `IconPicker.svelte`, imágenes PNG/SVG como `AppIcon` |
| Status de Task | Cápsula semántica de 32 px, menú anclado de hasta 160 px | `TaskStatusPicker.svelte`; `.glass-menu`, puntos por estado y check en la opción actual |
| Selector de fechas | Panel ≤ 292 px, días 30 px; material compartido con blur 6 px | `DateField.svelte` y `DatePicker.svelte`; anclaje al campo |
| Search popup | 780 × 620 px, limitado por viewport; radio 20 px | `.context-search.glass-popup`; vidrio gris, filtro único 6 px, sin velos blancos hijos |
| Settings | 1000 × 640 px, limitado por viewport; radio 20 px | `.settings-dialog.glass-popup`; material compartido, sidebar/main transparentes |
| Guardia y Move project | Radio 20 px, mismo material overlay; botones mínimos 36 px | `.glass-popup`, `.glass-secondary`, `.glass-action.primary` |
| Calendario de cumpleaños | Grupo 32 px con controles interiores de 28 px; calendario sólido | `HomePersonSection.svelte`, `.birthday-tools` |
| Campos cortos | 32 px; material de campo, controles HTML y etiquetas existentes | `.glass-field`, propiedades y relaciones compactas |
| Bienvenida | Campo de path compacto; acciones mínimas de 36 px | `App.svelte`, `.glass-field`, `.glass-action`, `.glass-secondary` |

Los límites responsivos y el layout exacto pertenecen al CSS vigente. A 420 px
ninguna acción debe quedar fuera del viewport ni introducir scroll horizontal
global. El contenido puede seguir usando scroll vertical local.

### Recetas de material y borde

El efecto surge de **tinte + sheen estático + borde direccional + relieve**.
El blur se suma sólo cuando hay contenido detrás que conviene difuminar.
Subir el blur o poner blanco opaco no reproduce la receta del sidebar.

| Familia de tokens | Claro / oscuro actual | Uso |
| --- | --- | --- |
| `--glass-sidebar-active` | `#bcbcbc70` / `#7373734d` | Selección lateral, alfa aproximado 44% / 30% |
| `--glass-nav-surface` | `#bcbcbc4d` / `#7373733d` | Tabs y grupos, 30% / 24% |
| `--glass-surface` | `#f7f7f7d9` / `#282828c7` | Marcos estáticos y acciones de Note; no define popups |
| `--glass-overlay-surface` | `#eeeeeead` / `#202020a8` | Todos los popups con vidrio; blanco suave al 68% / oscuro al 66%, sin velo adicional |
| `--glass-overlay-filter` | `blur(6px) saturate(1.15)` | Un filtro local por popup; `--glass-blur` es alias de esta receta |
| `--glass-overlay-text` | `#171717` / `#fafafa` | Tinta principal sobre el material compuesto |
| `--glass-overlay-muted` | `#1b1b1b` / `#f7f7f7` | Tinta secundaria sobre el mismo material |
| `--glass-breadcrumb-surface` | `#f7f7f785` / `#2828282e` | Migas, 52% / 18%; ASCII usa 48% / 12% |
| `--glass-field-surface` | `#d4d4d45c` / `#ffffff0f` | Campos, 36% / 6% |
| `--glass-content-surface` | `#bcbcbc24` / `#7373731f` | Relaciones, 14% / 12% |

Estos valores documentan el estado actual. En código **referenciá el token**;
si cambia la receta, actualizá esta tabla junto con CSS y capturas. El alfa no
equivale a la transparencia visual final: los gradientes y velos se componen.

`--glass-sidebar-sheen` combina un radial inferior y un gradiente vertical.
`--glass-sidebar-rim` es un gradiente de 155° con cinco zonas: luz a 4%/24%,
sombra a 46%, transición a 62% y luz a 84%. No es un borde blanco uniforme.
`--glass-sidebar-shadow` da relieve a la selección principal;
`--glass-nav-shadow` lo reduce en controles secundarios;
`--glass-card-shadow` es aún más tenue para contenido sólido.
`--glass-field-*` tiene su propio borde y luces interiores, más planos.

La implementación compartida del borde usa `::before` absoluto con
`inset: 0`, `padding: 1px`, `border-radius: inherit`, fondo
`var(--glass-sidebar-rim)` y máscara de dos gradientes blancos:

```css
/* Anatomía existente en src/style.css; reutilizar el selector compartido. */
-webkit-mask: linear-gradient(#fff 0 0) content-box, linear-gradient(#fff 0 0);
mask: linear-gradient(#fff 0 0) content-box, linear-gradient(#fff 0 0);
-webkit-mask-composite: xor;
mask-composite: exclude;
```

`::after` usa `inset: 1.5px` y `var(--glass-sidebar-inner-rim)`.
Ambas capas tienen `pointer-events: none`. El componente conserva su propio
contexto de posición (`relative`, `absolute` o `fixed`); no cambies a `relative`
un menú fixed para agregarle el marco. Si incorporás una clase nueva, agregala
a los selectores compartidos de **ambas capas y sus fallbacks**. Las clases
existentes `.glass-menu`, `.glass-popup`, `.glass-action` y `.glass-secondary`
ya están incluidas. No sobrescribas pseudoelementos que tienen otra función.

| Control | `--glass-control-rim-opacity` | `--glass-control-inner-opacity` |
| --- | ---: | ---: |
| Sidebar activo | 1 | 1 |
| Tab / indicador de vista | .65 | .60 |
| Breadcrumb | .25 | .30 |
| Herramientas / cabecera Note / secundarios | .50 | .35 |
| Menús y pickers | .60 | .35 |
| People / relaciones | .35 | .20 |
| People hover/foco | .60 | .35 |
| Popup | .80 | .45 |
| New / Save / confirmación | .75 | .50 |
| + / × superiores en hover/foco | .55 | .40 |

No apliques el marco direccional elevado a Search/Tag/Type: comparten la
receta de campo, que es más plana. People conserva `--bg` sólido incluso
cuando su marco muestra reflejos.

### Reutilización práctica

Estos ejemplos muestran clases, no componentes nuevos ni handlers sustitutos:

```html
<div class="task-toolbar-actions glass-tool-group" role="group" aria-label="Task actions">
  <!-- Botones existentes, con sus nombres accesibles y handlers. -->
</div>
<!-- New queda fuera del grupo anterior. -->
<button class="primary task-new">New</button>

<!-- Mantener el elemento, rol, posición y foco del menú existente. -->
<div class="page-actions-menu glass-menu" role="menu">…</div>
<dialog class="settings-dialog glass-popup">…</dialog>

<button class="primary glass-action">Save <kbd>⌘S</kbd></button>
<button class="glass-secondary">Cancel</button>
```

`New` mantiene su clase existente; Save/Retry y Save and continue comparten
`.glass-action.primary`. El material teñido se deriva en
[primary-color.ts](../src/lib/primary-color.ts): `readable(color, '#ffffff', 7,
'light')` genera `--glass-action-tint`. La superficie usa 96% de ese tinte;
hover mezcla 94% de tinte con negro. El sheen es tenue para conservar el
contraste de texto y atajo blancos. La base 7:1 deja margen; el resultado
compuesto debe alcanzar al menos 4,5:1. No sustituyas el tinte por el acento
crudo ni atenúes el `<kbd>` por separado.

Todos los popups con vidrio aplican `blur(6px) saturate(1.15)` **al material
abierto**, con `--glass-overlay-sheen` y `--glass-overlay-surface`. Search y
Settings conservan transparentes sus cuerpos internos; no agregues velos.
`::backdrop` sólo oscurece: claro
`#00000014`, oscuro `#00000030`. La superficie base es sólida y el material
translúcido se habilita con `@supports`; el fallback de accesibilidad está
después. No introduzcas otra capa blanca densa que vuelva a tapar el fondo.

### Estados y contratos que el estilo debe conservar

| Estado | Resultado visual | Contrato funcional |
| --- | --- | --- |
| Reposo | Reflejos estáticos; inactivos secundarios | Sin timers ni animación de gradientes |
| Hover | Tinte/relieve algo más presente; primario algo más oscuro | Sin cambiar alto, padding o posición del control |
| Presión | `--glass-pressed-shadow` interior | Sin desplazamiento artificial |
| Foco | Marca inferior neutra en controles por teclado. El bloque conserva su aspecto al seleccionarse | La modalidad cambia al usar teclado o puntero. Conservar selección, arrastre y foco accesible |
| Disabled | Tinta atenuada según control; marco de campo conservado | El atributo disabled y la operación siguen protegidos |
| Note bloqueada | Tag/Type con igual altura/material que al editar | Type y edición deshabilitados; destinos Tag/relaciones aún navegables |
| Saved | Estado neutro, sin crear una acción Save ficticia | Guardado explícito existente |
| Unsaved / error | Señal semántica de estado, Save o Retry teñido | Conservar borrador, error recuperable y atajo; no autosave por estilo |
| Guardia abierta | Cancel enfocado; secundarios neutros, Save destacado | Escape cancela; backdrop no decide; Discard y Save conservan sus rutas |
| Menor transparencia / mayor contraste | Fondos y bordes sólidos | Sin gradientes, rims, sombras ni blur; selección y foco siguen visibles |

Tag separa `.note-tag-list` (flex, `min-width: 0`, puede envolver) de su flecha
(`flex-shrink: 0`). El contenedor externo no envuelve. Un nombre largo se
trunca con tooltip; varios tags pueden aumentar el alto. No uses un contenedor
flex con envoltura compartida por texto y flecha: ese patrón produjo el Tag
innecesariamente alto de la revisión anterior. El bloqueo atenúa sólo la
edición, no la navegación a una etiqueta.

Type abre el menú compartido con la opción actual enfocada y visible.
Favorite sigue siendo checkbox real. URL adopta el material de campo y muestra
la dirección completa al pasar el cursor.
En relaciones, nombre y × no se anidan como botones entre sí.

### Movimiento

| Interacción | Receta vigente |
| --- | --- |
| Indicador lateral | `transform`, 280 ms, `cubic-bezier(.3, 1.45, .5, 1)`; fila+gap existentes |
| Indicador de vistas / ASCII-Photo | Posición y tamaño, 280 ms, `cubic-bezier(.3, 1.12, .5, 1)`; opacidad 120 ms |
| Icono lateral o tab de vista al clic | Jelly compartido, un ciclo de 1000 ms, limpieza 1050 ms; ver [iconos](icons.md) |
| Breadcrumb | Entrada/retorno compartidos, sin otra fila ni cambio de destino |
| Movimiento reducido | Cambio inmediato de indicadores y sin animación decorativa |
| Calendario de Due | Morph del material desde el rectángulo Due, 400 ms con asentamiento elástico; contenido independiente completo en 100 ms sin compresión; retorno 200 ms desde el frame actual; desmontaje al terminar o fallback 280 ms |
| Menús, pickers y herramientas flotantes | Curvas de Due con entrada de 160 ms y contenido completo en 100 ms sin espera inicial; origen en control o selección; expansión central contenida sin ancla visible. Texto sin escala; salida inerte de 200 ms desde el frame actual. |
| Diálogos y Center peek | Material de entrada de 400 ms, contenido completo en 100 ms detrás de su recorte, cierre de 200 ms. |

La extensión aprobada el 07/11/2026 se implementa explícitamente con
`liquidSurface` y transiciones de entrada/salida de `liquid-overlay.ts`; los
keyframes y tiempos compartidos viven en `liquid-motion.ts`. Incluye Page actions,
Peek mode, iconos, relaciones, herramientas, menús del editor (también `/` del
editor convencional), Nav, opciones de vista de las secciones/Milestones, Search,
Settings, Move project, guardia de cambios y Center peek. Los selects y diálogos
del sistema, tooltips no interactivos, disclosures documentales y Side/Full peek
conservan sus patrones. Las barras expansibles del editor convencional siguen
siendo controles en el flujo, no popups.

Cada dueño conserva su DOM, posición, foco y operaciones. Durante el morph,
una capa decorativa del material copia la óptica local:
`aria-hidden`, inert, sin foco ni eventos. En menús/pickers entra en top layer
mediante un popover manual para evitar recortes por sus ancestros. La capa
incluye el sheen breve y no contiene controles ni contenido del usuario. El
material del dueño se suspende durante esos frames para evitar dos filtros;
su texto aparece por opacidad, sin heredar la escala. Desde
`accelerate-popup-content-reveal`, menús/pickers completan la entrada en 160 ms,
retirando antes la capa temporal que puede filtrar su propio texto. El contenido
alcanza opacidad completa en 100 ms, sin espera inicial deliberada. Al terminar se retiran la
capa, efectos y observadores; la superficie recupera exactamente su material.
Scroll/resize y cambios de altura reposicionan la capa sólo mientras existe.
Sin soporte de popovers los menús/pickers aparecen sin morph.

Los diálogos y Center peek colocan el vidrio local detrás de sus controles:
el blur nunca tapa su propio texto. El contenido real arranca al 24% de su
opacidad original y alcanza opacidad completa en 100 ms.
Se recorta a los límites redondeados del vidrio en movimiento, sin escalar texto,
clonar controles ni mostrar un panel deliberadamente vacío. Conservan 400/200 ms;
Due conserva material de 400 ms y también revela contenido en 100 ms; los
menús/pickers usan 160 ms. Los cierres siguen en 200 ms. El recorte original se restaura
al terminar o cancelar el efecto. Svelte conserva la presencia y el navegador
reproduce la interpolación finita.

Desde `improve-native-render-scheduling`, material, opacidad y recorte se
reproducen con Web Animations en un reloj compartido del navegador. La geometría
de recorte se prepara al abrir y sólo se recalcula por resize/scroll real durante
la transición: no se leen rectángulos ni se fuerza `currentTime` en cada tick.
Se muestrean las curvas del material para mantener las esquinas del recorte
alineadas sin escalar el texto. Una salida interrumpida captura el estado
actual una sola vez; las preferencias cancelan y limpian los efectos.

Los nodos condicionales usan entrada/salida separadas de Svelte, con preparación
diferida después de posicionar o `showModal`. Una salida captura el estado visual
actual. PageTools usa presencia persistente: conserva la sección y su buffer;
la representación saliente permanece como `hidden`/inert/`aria-hidden` hasta
terminar. La presencia persistente espera `Animation.finished`, sin otro tween
de JavaScript. Nav conserva `<details>` y su disposición en el flujo; el adaptador
demora el cierre visual, sin convertir sus opciones en un menú flotante.

Search y las decisiones de la guardia esperan el desmontaje modal antes de
continuar la navegación para que la devolución de foco no lo quite al destino.
Escape resuelve primero un overlay activo dentro del detalle, incluido el
selector de iconos. `Reduce Motion` omite los efectos y cancela los activos;
contraste/transparencia reducida conservan superficies sólidas. Ver
[inventario, pruebas y límites](verification-liquid-overlays.md).

Reutilizá `slidingTabs` y el reproductor de iconos. No crees otro RAF, intervalo,
animación perpetua de brillo o renderer para dar sensación de vidrio.

- Reutilizá los menús y pickers existentes antes de crear otro patrón de
  posición, foco o cierre. Un menú montado recibe vidrio; al cerrarse, el filtro
  desaparece. No filtres el backdrop ni el cuerpo entero de la página.
- Mantené el foco de teclado visible con la marca de `--keyboard-focus-ink` en
  los controles. En el título y el contenido del documento, el cursor de texto
  indica el foco y el área de escritura queda sin línea inferior. Usá borde,
  posición o etiqueta, según el control, para señalar selección, destino de
  arrastre o estado.
- Al arrastrar un bloque desde los seis puntos, usá una línea de acento en la
  posición de inserción. El espacio lateral del panel también sirve de destino.
- Botones primarios usan `--accent` y texto con contraste; botones secundarios
  y superficies de navegación son neutros. No uses el acento como fondo de
  sidebar, Home o diálogos. La acción `New` de las barras de sección usa un
  vidrio teñido con el color primario elegido (`--accent`, azul por defecto),
  con borde direccional al 75%, reflejo interior al 50%, sheen tenue, sombra corta
  y texto blanco. `--glass-action-tint` se deriva del color primario con contraste
  base de al menos 7:1 contra blanco para dejar margen a los reflejos; el fondo
  compuesto se verifica a 4,5:1 en reposo y hover. Su fallback usa ese tinte
  sólido. La presión añade relieve interior; hover oscurece levemente el tinte.
  Save/Retry, confirmaciones, creación contextual y bienvenida reutilizan esta
  receta donde se indica; el resto conserva su jerarquía existente.
- Conservá la jerarquía, densidad y anchos de los componentes existentes.
  Los cambios de apariencia no deben mover el scroll, perder borradores ni
  alterar el orden de teclado.
- En fechas compactas, dejá 8 px de separación lateral y usá el selector compartido.
  En relaciones, alineá cada etiqueta con el
  texto de la primera acción o destino y dejá que las siguientes líneas envuelvan.
  En grupos de acciones con un campo etiquetado, alineá los botones con el
  control, no con el centro del conjunto de etiqueta y campo.
- Created y Modified en las listas de Notes usan el mismo formato que Planned y
  Due en Scheduled, con 5 px entre cada etiqueta y su fecha. Las dos columnas
  conservan sus posiciones aunque falten vínculos o tipo y pasan juntas debajo
  en espacio estrecho.
- Los nombres de personas vinculadas a una Note se muestran en Relations.
- Code usa un selector compacto al inicio, superficie sólida y texto monoespaciado.
  El resaltado tiene paletas por tema y el código puede desplazarse dentro del bloque.
- Los calendarios de cumpleaños y tareas comparten grilla sólida y navegación
  anterior/Today/siguiente agrupada. En ventanas angostas desplazan sólo la
  grilla; los controles y nombres accesibles permanecen disponibles.
- Interests y Relations de Person presentan hasta dos etiquetas, un campo
  corto de alta y +N para buscar o quitar valores. Las comas forman parte del
  texto de cada interés y permiten agregar varias etiquetas en Relations.
- Los textos propios de la interfaz, incluidos errores del núcleo, etiquetas accesibles y metadatos generados, se escriben en inglés, según
  `docs/plan-noteka.md`. La documentación y los artefactos OpenSpec van en
  español con sus headings estructurales en inglés.
- Las barras de vistas de las páginas de sección comparten el ritmo de Tags:
  sin margen superior, `padding-bottom: 13px` y `gap: 8px`. Las secciones sin
  bloque `.task-capture` reservan además `padding-top: 44px` para que la fila de
  vistas mantenga la alineación compartida, incluida People y Tags sin capturas
  superiores duplicadas. No agregues márgenes
  verticales por sección. Milestones usa el mismo ritmo sin la reserva de 44px.
- En Home, todas las barras de vistas comparten el espaciado de Tags:
  `padding: 10px 0 8px`, `margin: 0 0 5px` y `gap: 8px`. La fila de vistas
  queda 10px debajo de la tarjeta de sección y el contenido empieza 13px
  después. No uses el `padding-top: 2px` base ni márgenes particulares.
- Cada sección de listas expone una sola acción de creación contextual (`New`)
  en la barra de vistas; no dupliques botones de captura sobre la lista. Las
  acciones de creación `New` y `New ...` de las barras usan `+` de 16 px; las
  filas `New page`/`New task` dentro de grupos siguen siendo acciones contextuales
  discretas con el mismo icono de 16 px.
- Las tareas de las listas de Home, Tasks y el detalle de Project usan un checkbox real
  (`role="checkbox"`, `aria-checked`) separado del botón que abre la tarea. El
  pendiente es un cuadrado vacío con borde neutro. Doing y Done comparten el
  tinte de la acción primaria y se distinguen por el guion y el check blancos.
  El toggle actualiza `state` mediante
  `entity.update`, refresca la vista y se deshabilita mientras hay una operación
  en curso. No anides el checkbox dentro del botón de apertura.
- En listas agrupadas por proyecto, la fila no repite el chip del proyecto que
  ya identifica la cabecera del grupo; conservá estado y fecha en un eje estable.
- Today muestra Planned y Due con texto visible junto a cada fecha disponible, en
  columnas de metadata. En ventanas angostas las fechas pasan debajo del título.
- Today marca las tareas High con una llama pequeña de rojo cálido después del título, con el
  inicio de los títulos alineado entre prioridades. El botón de la tarea incluye
  High priority como descripción accesible. El menú Priority muestra la misma
  llama en la opción High.
- En los grupos de tareas de Tasks y Home, la flecha de 16 px en un botón de
  28 px alterna el grupo. El nombre y el icono del proyecto abren su detalle.
  En las demás agrupaciones, `<summary>` alterna el grupo y el botón `Open`
  (↗, 28 px) del extremo derecho abre el destino relacionado.
- Las etiquetas de atajo se generan con `src/lib/shortcuts.ts` (`⌘` en macOS,
  `Ctrl` en Windows); no hardcodees el modificador en el markup.
- Un disparador de popover lo cierra al activarse de nuevo. Aplica a relaciones
  (chevron y Add tag/person), Status, Due, icono y menús. El foco queda en el disparador.
- Backlinks usa una cápsula neutra arriba del título y el popup de relaciones
  para mostrar cada página de origen con su icono, título y sección. El popup
  ajusta su ancho al panel de detalle.
- Status y Priority de Task y Type de Note abren el menú con foco en la opción actual. Las
  flechas y Home/End recorren las opciones. Enter, Space o un clic eligen el
  valor para el borrador y devuelven el foco al campo. Escape devuelve el foco
  al campo. Clic exterior y Tab permiten continuar en el control de destino.
- Planned y Due del detalle de Task comparten el calendario y la cápsula de
  campo. Planned usa el icono de semana. Ambas fechas se pueden
  elegir o limpiar con teclado y quedan en el borrador hasta guardar.
- Status, Project, Due, Priority y Planned forman una cuadrícula que ajusta las
  columnas al ancho disponible. Page info usa la superficie del menú de tres
  puntos y contiene los metadatos técnicos de la tarea.
- Las filas de listas (`.home-item`) pintan un único fondo `--hover` en todo su
  ancho, incluida la columna del checkbox y la meta. El botón de apertura, el
  checkbox y las referencias internas no agregan un segundo fondo al pasar el
  cursor; el hover no cambia alto, padding ni posición. Aplica a Home y a las
  páginas de sección que reutilizan la fila.
- Los campos de fecha abren un calendario compartido sobre `.glass-menu`
  (`--glass-overlay-surface`, `--glass-overlay-sheen`, borde/reflejos compartidos y
  `--glass-blur`); no usa el popup nativo del WebView. Mide como máximo 292 px,
  se ancla debajo del campo (arriba si no cabe), se limita al viewport y se
  reposiciona con scroll y resize. La grilla va de lunes a domingo con días de
  30 px (36 px con puntero grueso). El día seleccionado y el día con foco visible
  usan texto blanco sobre `--glass-action-tint`. El foco de teclado subraya el número y hoy
  conserva su borde de acento. Teclado: flechas, Home/End,
  PageUp/PageDown, Enter y Escape; el foco vuelve al campo. Abre con un
  morph de 400 ms desde el rectángulo real del campo, con expansión y
  asentamiento elástico. Sólo `.date-picker-material.glass-menu` se deforma:
  el contenido hermano aparece con fundido/traslación pequeña, sin aplastar
  números ni texto. El radio compensa la escala inicial para conservar la
  cápsula. Cierra en 200 ms hacia el campo, capturando el frame actual si la
  apertura seguía en curso; el panel queda inerte y se desmonta al terminar
  (fallback 280 ms). Las animaciones finitas usan Web Animations API y se
  cancelan al desmontar o activar movimiento reducido; no hay otro RAF.
  El material mantiene un único blur local y el sheen es breve.
  Ver [investigación y evidencia](verification-due-liquid-morph.md). Con movimiento reducido no hay
  animación de entrada, cierre, sheen ni de mes; con transparencia reducida o
  contraste alto el panel vuelve a `--surface` sólido sin blur y sin sheen.
  El botón muestra la fecha corta (`Nov 7, 2026`) o `Empty` con los tokens de
  campo compacto (`--glass-field-*`, radio 16 px). Los campos de Project, Goal,
  Milestone y Person permiten escribir una fecha ISO y confirmarla con Apply.
  El foco vuelve al botón al elegir con Enter o Escape.
- Los Boards de Projects, del detalle de Project y de Sub-Tasks comparten
  columnas tintadas, tarjetas sólidas, vista previa de tarjeta completa y el
  indicador de posición. En el detalle de Project, Move se abre con clic
  secundario o Shift+F10. En Sub-Tasks esos gestos abren un menú compacto con
  Delete y Alt+Enter abre Move. Toda la tarjeta permite arrastrar.
- El checkbox de una tarea Doing muestra un guion blanco centrado sobre el
  tinte de la acción primaria y expone el estado mixto a lectores de pantalla.
- Sub-Tasks es un bloque del documento y usa el control de seis puntos del
  editor para moverlo o borrarlo. Borrar el bloque conserva las tareas vinculadas.
  Los movimientos entre tarjetas guardan el estado y la posición.
- Los botones de creación de Sub-Tasks explican al pasar el puntero cuándo
  corresponde guardar la tarea padre. El tooltip se abre sobre el tablero o el
  calendario, fuera del recorte de la zona desplazable.

## Temas, accesibilidad y rendimiento

Comprobá cada superficie en temas claro y oscuro, con al menos dos colores
primarios distintos y en anchuras estrechas. El fondo de vidrio debe seguir
neutro al cambiar el color primario. Con `prefers-reduced-transparency: reduce`
o `prefers-contrast: more`, los overlays adoptan fondo sólido y se elimina su
desenfoque. Respetá `prefers-reduced-motion` y las condiciones de pausa del
renderer ASCII. Cualquier popup que deje la portada visible —Search, Settings o
Center peek — bloquea los controles del fondo pero mantiene su animación. No
restaures las pausas de Search, Settings ni Center peek para satisfacer una
expectativa de pruebas anterior a esa decisión. Full page, la pestaña inactiva,
el documento oculto, la portada fuera de vista y el movimiento reducido sí
suspenden el render.

El renderer ASCII es el único consumo sostenido de Home en reposo. En una
medición WebKit (Playwright, 1512×982, dpr 1, portada visible y sin
interacción) ocultar el canvas lleva WebContent de ~13% a ~0,2% de un núcleo y
al proceso GPU de ~29% a ~0,1%: el costo es del render, no del shell. La
cadencia se adapta sin cambiar la escena: 120 FPS como máximo mientras la
ventana tiene foco y el intervalo real se sostiene (diez frames tardíos seguidos
bajan el objetivo a 60 y después a 30), 30 FPS con la ventana sin foco, y pausa
mientras se recorre Home, con reanudación 160 ms después del último scroll. El
contador de frames del canvas se publica como máximo cada 250 ms; no forma
parte de la presentación. Las escenas y mezclas siguen su tiempo activo; el
canvas usa contención de pintura/layout/estilo y solicita una capa de composición
sin modificar dimensiones o cadencia. El foco
se sigue con `focus`/`blur` del documento y `onFocusChanged` de la ventana Tauri.
Estas condiciones se suman a las pausas ya exigidas (movimiento reducido,
documento oculto, pestaña inactiva, portada fuera de vista); un popup que deja la
portada visible sigue sin pausarla.

Side peek conserva su deslizamiento de 260 ms, anchos y protección de borradores.
Su botón de cierre usa un chevron hacia la derecha. Center peek y Full page
usan una X para cerrar el detalle y volver al origen.
Center peek conserva la misma capa de atenuación cuando el puntero entra o sale
del panel. Al cerrar, el panel y su capa pierden opacidad juntos durante la
salida de 200 ms, mientras la vista de origen sigue visible. Si el punto de
retorno es mayor que el panel, el material se retrae alrededor del centro.
Animá su `transform`, no `right`, y volvé a `none` al terminar para conservar el
posicionamiento de menús fijos respecto del viewport. Durante transiciones de ancho o resize continuo,
la portada sigue dibujando con su buffer existente y actualiza buffers/cachés
una vez transcurridos 90 ms sin cambios de tamaño. El primer tamaño y el modo
de movimiento reducido se aplican de inmediato; el tamaño final conserva DPR y
nitidez. Evitá recrear las tres escenas por cada frame de una transición del shell.
La pista kind/title de una fila sólo describe el destino: el panel obtiene el
original fresco una vez y habilita la edición sin esperar relaciones, dashboard
o recursos externos. Esas lecturas secundarias respetan la selección/generación
vigentes y no pueden reemplazar un borrador ni desactivar su guardia de cierre.

Las animaciones decorativas sobre hijos de `svg` (`g`, `path`) obligan a WebKit a
rearmar el layout del documento en cada frame: en la misma medición, los nueve
iconos del clima con 17 animaciones de `transform` produjeron ~148 muestras de
relayout en 3 s, con `RenderView::layout()` completo por cuadro. Cada pieza
animada se dibuja como un elemento `svg` propio, posicionado de forma absoluta
dentro del icono, y las distancias de las keyframes se expresan en porcentaje del
icono para conservar la escala. Con esa estructura el relayout es 0 y la
transformación se compone; una animación equivalente de opacidad también mide 0.
No animes `transform` sobre hijos de `svg`: movelo al elemento `svg` o a un
contenedor HTML.

Para texto normal buscá contraste de al menos 4,5:1 sobre el fondo compuesto.
Medí el resultado real o probá extremos claros y oscuros detrás de un overlay;
un valor RGBA aislado no demuestra contraste. Mantené el desenfoque acotado a
superficies abiertas y evitá filtros permanentes, animaciones decorativas y
dependencias para simular vidrio. Un cambio de CSS no prueba por sí solo que el
consumo de CPU o GPU sea igual; medilo si se hace una afirmación de rendimiento.

El método usado para verificar los controles de esta serie es capturar su
superficie real, desactivar transiciones durante la medición y ocultar **sólo
la tinta** (texto/iconos/sombra de texto), sin quitar las capas de material.
Tomá el color calculado de la tinta antes de ocultarla y comparalo con píxeles
interiores representativos de esa captura usando luminancia sRGB/WCAG. Excluí
el borde antialiasado, que no es fondo del texto. Esperá la carga real de
resultados/relaciones y el fin de las animaciones antes de medir. Para popups,
probá además fondos extremos claros/oscuros y cambios de color detrás: una
variación medible confirma transmisión, pero no prueba blur o refracción nativa.

Los screenshots del atlas son referencias visuales, **no un informe automático
de contraste ni pruebas de rendimiento**. Las mediciones funcionales/composicionales
previas y sus límites están enlazados debajo.

### Errores que no deben repetirse

- **Vidrio convertido en panel blanco:** acumular tintes opacos, radial blanco y
  velos en hijos tapa el fondo. Inspeccioná la composición completa; mantené un
  material por popup, con cuerpos internos transparentes.
- **Menús fixed desplazados:** `filter`, `backdrop-filter` o `transform` en un
  ancestro pueden cambiar su bloque contenedor. Las barras de herramientas y
  acciones de Note usan material estático sin filtro. Probá el menú abierto en
  side/center/full peek y con scroll.
- **Tag de dos filas con un valor:** mantené la flecha fuera de la lista que
  envuelve. No soluciones el problema aumentando el alto mínimo.
- **Disabled con otro material:** no bajes la opacidad de todo el marco Tag/Type.
  Conservá luces, borde y alto; cambiá la tinta y respetá qué acción sigue activa.
- **Select distinto en WebKit:** `appearance: none` afecta el marco; la flecha
  decorativa no captura eventos y el menú de opciones sigue siendo nativo.
- **Search con doble padding/decoración:** el wrapper da el padding y el input
  interior no; normalizá `appearance`/decoraciones nativas. Mismo placeholder,
  peso y alto que el lateral; nombres accesibles específicos conservados.
- **Primario con texto blanco ilegible:** usá `--glass-action-tint`, no el color
  elegido sin ajuste. Medí reposo y hover con más de un acento; el atajo hereda
  blanco sin opacidad extra.
- **Fallback anulado por especificidad:** reglas genéricas de modal excluyen
  `.glass-popup`; alternativas accesibles van después de materiales y retiran
  ambas capas del borde. Comprobá el estilo calculado, no sólo media queries.
- **Foto o badge teñido por el vidrio:** People mantiene base sólida, imagen
  original y colores semánticos. El sheen queda detrás del contenido.
- **Prometer equivalencia Apple:** el borde CSS y los reflejos no desplazan ni
  refractan píxeles. El soporte de `backdrop-filter` no demuestra composición
  idéntica en headless WebKit, Chromium y WKWebView de Tauri.

## Capturas de referencia y reproducción

La [galería Liquid Glass](design/liquid-glass/README.md) contiene ambos temas,
medidas/procedencia y los estados de navegación, herramientas, People, notas,
menús, relaciones, Settings, Search y guardado. Usa un corpus sintético nuevo;
no incluye las notas/contactos privados de los adjuntos originales.

![Navegación y contenido en tema claro](design/liquid-glass/chromium/overview-light.png)

![Note con campos compactos, cápsulas y contenido sólido en tema oscuro](design/liquid-glass/chromium/note-dark.png)

![Search con vidrio blanco luminoso y desenfoque corto, 10/11/2026](design/bright-glass/chromium-search-light.png)

El primer ajuste de Search y su comparación antes/después están en la
[verificación del vidrio transparente](verification-search-clear-glass.md).
La [extensión actual a todos los popups](verification-clear-popup-glass.md)
incluye Settings, menús, pickers y confirmaciones. El atlas del 04/11 conserva
la receta de su fecha; no se usa como receta alternativa vigente.

Para regenerar desde la raíz, con Node/npm, Rust y los prerrequisitos del
[entorno de desarrollo](development.md):

```sh
npm run build
cargo build -p noteka-cli
npm run design:screenshots
```

Se usa Playwright CLI `0.1.22` mediante npx y su Chromium headless predeterminado.
Si falta el motor, instalá el browser que indique el diagnóstico del CLI fijado.
Para inspección adicional con WebKit: `NOTEKA_TEST_BROWSER=webkit npm run
design:screenshots`; no lo uses para sustituir silenciosamente las referencias
Chromium. Cada motor escribe su propio subdirectorio.

El generador [capture-liquid-glass-guide.mjs](../scripts/capture-liquid-glass-guide.mjs)
ejecuta [el recorrido](../scripts/capture-liquid-glass-guide.cjs) sobre el build
de producción, verifica estados y bloquea solicitudes externas del frontend.
Usa el puente de pruebas existente con CLI Rust real/SQLite temporal; no abre
workspaces del usuario ni accede a pantalla o IPC nativos. Prepara artefactos en
`output/playwright/liquid-glass-guide/` y sólo tras completar el recorrido copia
los PNG y un `manifest.json` saneado a `docs/design/liquid-glass/<motor>/`.
El manifest registra motor/versión, tema, acento, viewport, DPR, estado y SHA-256
de fuentes/PNG. Revisá las imágenes y el diff antes de versionarlas.

Viewport habitual 1440 × 900 CSS px, DPR 2, movimiento reducido para encuadres
estables; guardia estrecha a 420 × 740. El frame de la portada, fuentes y raster
pueden variar entre ejecuciones/OS. No son golden tests bit a bit ni capturas
de Liquid Glass nativo. La composición de WebKit headless puede transmitir un
fondo más nítido que Chromium aunque compute el blur; registrar una diferencia
real es preferible a maquillar la imagen o subir el filtro sin verificar.

## Verificación al crear una pantalla

1. Elegí el nivel de superficie de la tabla y reutilizá los tokens y patrones
   existentes.
2. Revisá el tema claro y oscuro, cambio de acento, foco por teclado, lectura,
   scroll, vista estrecha y preferencias de transparencia y movimiento.
3. Ejecutá la compilación y los recorridos pertinentes. Para tema/contraste:
   `node scripts/headless-system-theme-smoke.mjs`. Para cambios visuales
   compartidos, regenerá la galería y revisá los PNG, además del flujo funcional
   afectado. Las suites históricas `headless-page-actions` y
   `headless-ascii-side-peek` conservan expectativas antiguas documentadas en la
   evidencia: un selector `Create in Tasks`, blur exacto de 8 px y pausas de
   Search/Center peek. Esos fallos conocidos no son pruebas verdes ni justifican
   restaurar decisiones sustituidas; el comportamiento vigente de los popups se
   verifica con `headless-ascii-popups`.
4. Inspeccioná la ventana nativa cuando el acabado dependa de composición o
   de la posición real del panel; anotá lo que no se haya verificado.

El alcance y las limitaciones del rediseño inicial están en
`docs/verification-neutral-glass.md` y en el cambio OpenSpec
`refine-neutral-glass`.

Evidencia específica de la serie consolidada (pruebas históricas; no confundir
con una nueva ejecución de todas las suites al generar el atlas):

La ejecución nueva de build, atlas, tema y revisión documental se registra en
[verificación de consolidación](verification-liquid-glass-consolidation.md).

| Área | Verificación |
| --- | --- |
| Sidebar | [Material, navegación y fallbacks](verification-sidebar-liquid-glass.md) |
| Tabs, breadcrumbs, vistas, New | [Controles y contraste compuesto](verification-liquid-glass-controls.md) |
| Search lateral | [Geometría y estados](verification-sidebar-search-capsule.md) |
| Herramientas, menús y ASCII/Photo | [Composición e interacción](verification-glass-tools-and-popovers.md) |
| People, relaciones y Note | [Tarjetas, cápsulas y corrección Tag/Type](verification-people-and-note-glass.md) |
| Settings y Search | [Transmisión, contraste y límites por motor](verification-settings-and-search-glass.md) |
| Save y guardia | [Cancel/Discard/Save, errores y reintento](verification-save-guard-glass.md) |

La [verificación de adopción ampliada](verification-complete-liquid-glass-adoption.md)
registra los avances y controles pendientes de este cambio.
