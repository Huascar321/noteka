# Design

## Decisions

- Proyectar `source_created_at` como metadato opcional de `home.query`. Cada fecha de origen tiene fallback independiente a la fecha local. La UI formatea en inglés con el mes abreviado y la zona de la consulta.
- Compartir la tipografía y el espacio de 5 px de Planned/Due entre etiqueta y fecha. La grilla de Notes reserva posiciones para referencias, tipo, Created y Modified. En un contenedor estrecho, la referencia y el tipo pueden ocupar una línea y las fechas quedan juntas debajo.
- Conservar las claves de iconos. Las variantes locales de Task y Tag usan relleno y recortes con máscaras. Jelly reproduce la misma figura que el SVG estático. Notes → All usa el icono de Notes.
- Omitir personas en la presentación de filas de Notes, incluida la sección de Home. Relations conserva la consulta de los vínculos.
