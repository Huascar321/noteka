# Design

## Decisions

- Reutilizar el marcado de enlace con un destino `noteka://note/<UUID>` validado. El texto visible queda en el documento y el UUID permite abrir la nota aunque cambie de título.
- Consultar `entity.list` al iniciar y `search.query` al escribir. Filtrar notas activas y descartar respuestas anteriores al cambiar de consulta o cerrar el selector.
- Navegar por el editor y sus guardias existentes. Guardar el enlace junto con el borrador actual.
