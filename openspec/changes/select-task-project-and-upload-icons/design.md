# Design

Project usa el selector de relaciones existente. En una tarea nueva, elegir o quitar un proyecto modifica sólo la semilla `context` de `entity.create`. Rust guarda la tarea y su vínculo en una misma transacción.

El selector de iconos envía un archivo local de hasta 1 MiB a la operación de adjuntos. Rust verifica el formato y conserva los bytes originales. El detalle guarda la referencia de imagen existente. PNG y SVG se cargan como imágenes en AppIcon, incluido el SVG en contexto de imagen, sin insertarlo en el DOM como marcado.

Los adjuntos importados siguen el mismo ciclo de vida que los demás originales del workspace. No cambia el formato de entidades ni la base de datos.
