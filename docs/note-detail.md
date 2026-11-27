# Detalle de una Note

La Note abre su página original con icono, título editable, propiedades compactas,
relaciones y cuerpo. La composición toma como referencia el detalle de Notes
observado en Notion; los valores principales pertenecen al workspace local.

- **Tag:** abre los tags locales relacionados. La flecha abre un selector para
  buscar etiquetas por nombre y agregar o quitar vínculos. Con el campo vacío,
  **Empty** también abre el selector. En un borrador, **Save** guarda la nota y
  sus etiquetas juntas. En una nota creada, los vínculos se guardan al elegirlos
  y se conserva el borrador de título, propiedades y contenido.
- **URL:** campo local editable que acepta HTTP y HTTPS. Usa la URL del export
  si la nota aún no tiene un valor local. Editar o borrar el campo se guarda
  con la nota y conserva el snapshot importado.
- **Favorite y Type:** controles locales editables. Type comparte el menú de
  Status y Priority. Cada opción tiene su icono y **No type** limpia la categoría.
- **Relations:** **Add project** y **Add person** funcionan desde el borrador.
  Projects y People muestran chips individuales con una × para desvincular.
  Se muestran hasta dos por fila y **+N** permite ver y desvincular el resto.
  **Save** guarda la nota y sus vínculos juntos.

Una Note nativa o normalizada muestra la revisión en **… → Page info**.
Las páginas que aún conservan propiedades importadas proyectadas las muestran
en **View details**.

## Escribir contenido

Actualización 26/10/2026: el cuerpo usa el [editor contextual](note-editor.md):
barra sobre selección, slash filtrable junto al cursor y controles laterales por
bloque. Export, External resources y Attachments pasan a la barra superior;
sus paneles conservan campos, condiciones y operaciones explícitas.

Hacé clic en el cuerpo o presioná Enter desde el título para escribir en el
párrafo inicial. `/` abre los comandos de bloques, incluyendo encabezados,
listas de tareas y código.

El contenido se guarda explícitamente con Guardar o ⌘S/Ctrl+S. Navegar con cambios
pendientes conserva Guardar/Descartar/Cancelar. Código, adjuntos, tablas y bases
incrustadas siguen usando el editor compartido y sus límites anteriores.

## Contenido importado

El prefijo del importador se proyecta como propiedades. En páginas acreditadas
como Notion/Notes, el primer párrafo plano de propiedades repetidas también puede
ir a View details: exige marcador reconocido, tres coincidencias exactas, nombres
admitidos únicos y ausencia de contradicciones. El texto ambiguo permanece en el
cuerpo. Editar recompone todos los bloques originales del prefijo, con sus IDs.
No se reescriben documentos al abrir ni se corrige contenido de la fuente.

La normalización explícita de Notes identifica los bloques acreditados con el
export original, conserva un respaldo restaurable y retira esos bloques en un
lote con revisión esperada. Las URLs válidas del export pasan al campo local
cuando falta un valor y se conservan el cuerpo restante y sus identificadores,
los vínculos y las fechas. Las demás colecciones siguen leyendo sus prefijos.

Goals y Milestones mantienen sus propios campos y controles. El detalle de Task,
la biblioteca Notes y Home conservan sus flujos. No se agregan Content,
comentarios, autoguardado ni funciones de Meeting Notes.

Los [grupos de herramientas](page-tools.md) usan iconos para Exportar, Recursos
externos y Adjuntos. Cada icono abre su panel; las operaciones siguen siendo explícitas.

Ver [revisión acotada](verification-note-detail.md).

Actualización 26/10/2026: el detalle comparte [Side/Center peek, Full page y New
tab](detail-peek.md), con una preferencia global local para nuevas aperturas.
El [indicador persistente](scroll-outline.md) representa título y H1/H2/H3 del
cuerpo y mantiene scroll independiente del origen.
