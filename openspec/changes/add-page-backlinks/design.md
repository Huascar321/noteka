# Design

Los enlaces persistidos mantienen su destino por UUID. El selector usa `noteka://note/` para Notes y `noteka://task/` para Tasks.

La operación `document.backlinks` lee SQLite. Prefiltra los documentos de Notes y Tasks por URI y confirma cada coincidencia en las marcas de enlace de bloques y descendientes. Devuelve una fila por página activa de origen, con su título actual, conteo total y cursor. La consulta incluye menciones anteriores y refleja el último guardado sin migraciones ni escrituras derivadas.

El contador se obtiene como lectura secundaria. El popup usa el menú compartido y abre un detalle por la navegación habitual. La lista trae páginas adicionales a pedido y se actualiza al reabrirla.
