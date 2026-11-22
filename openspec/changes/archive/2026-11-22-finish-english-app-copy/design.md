## Context

El adaptador de escritorio propaga el mensaje de Rust. Las vistas también contienen etiquetas literales y textos generados por el núcleo.

## Goals / Non-Goals

Completar el inglés de la aplicación y de sus mensajes de operación. Se conserva la semántica del contenido almacenado, identificadores de protocolo, alias de búsqueda y muestras de documentos.

## Decisions

Corregir cada mensaje en el componente que lo produce. Los controles y clientes reciben el mismo resultado y el código del error sigue siendo estable. Comprobar etiquetas del frontend, mensajes comunes y errores de adaptadores, incluidas cadenas sin acentos.

## Risks / Trade-offs

Una aserción o un consumidor que comparaba el mensaje humano puede depender del idioma anterior. Actualizar las pruebas aplicables y mantener IDs, valores de esquema y códigos estructurados.
