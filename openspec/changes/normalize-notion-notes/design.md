# Design

Se contrasta por ID de origen el párrafo ambiguo con el Markdown original. El
plan conserva los bloques originales exactos, incluidas las propiedades
históricas URL Base y URL Icon, y sólo cambia una URL sin valor local cuando
el campo compatible puede representarla. El respaldo canónico se restaura en
una copia y se verifica con el plan antes de aplicarlo en el workspace.

La operación de mantenimiento aplica un lote SQLite con revisión esperada,
valida el prefijo y el documento restante, registra cambios y actualiza el
índice sin cambiar las fechas de edición. El alcance se restringe a Notes de
Notion. Se conserva el lector de las demás colecciones y respaldos aún vigentes.

Projects y People de una Note reutilizan la misma fila de chips para mostrar
y desvincular destinos. Se acumulan los vínculos junto con tags en el borrador
y se envían con entity.create.
