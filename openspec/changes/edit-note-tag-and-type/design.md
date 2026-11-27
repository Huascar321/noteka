# Design

## Decisions

- Las etiquetas de una nota nueva se seleccionan localmente y se guardan como relaciones junto con la entidad. `entity.create` admite `contexts` opcional además de `context`, valida los destinos y descarta duplicados en la transacción existente.
- El selector de vínculos recibe las etiquetas del borrador. Las notas guardadas siguen usando las operaciones de relación existentes.
- Type usa el mismo disparador, material, navegación por teclado y manejo de foco que Status y Priority.
- Cada opción de Type muestra un icono a la izquierda de su etiqueta. Las categorías reutilizan el catálogo visual de Noteka y No type usa un círculo.
