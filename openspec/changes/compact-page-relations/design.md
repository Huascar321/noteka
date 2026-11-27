# Design

## Decisions

- Acotar a dos cápsulas por grupo en Relations. Truncar su texto cuando falte espacio y conservar el nombre completo como título del botón. Mantener +N junto a Add en el layout envolvente.
- Reutilizar el panel de relaciones, su material y su búsqueda local. Usar los vínculos ya cargados, incluidos los archivados. Limitar la altura del panel a 320 px y desplazar su lista internamente.
- Cada fila separa la apertura del destino de la × que quita su vínculo por ID. Reutilizar las operaciones, revisiones, reglas de bloqueo y preservación del borrador de las cápsulas.
- Conservar el panel para desvinculaciones sucesivas. Si desaparece +N, usar Add como ancla y destino de foco al cerrar. En Related pages de Person usar el primer vínculo visible o Add tag si el grupo queda vacío. Tras una desvinculación enfocar la siguiente × disponible o la búsqueda.
- Related pages de Person comparte el panel y muestra la lista mixta de vínculos de ese grupo, con iconos por tipo. La × usa el ID de la relación y conserva las reglas de revisión para vínculos entrantes.

## Scope

El resumen se aplica a todos los grupos de Relations, los campos de vínculos de Note, Task y Goal, Goal Projects y las listas de texto Interests y Relations de Person. Los vínculos se guardan mediante la operación de relación existente. Los valores de texto de Person siguen en el borrador hasta Save. Los campos escalares, las tablas de contenido y la metadata importada son superficies distintas. El editor conserva las acciones iniciales y el atajo Enter en el título. No hay migración.
