# Design

## Decisions

- Reutilizar el calendario existente. La selección y el foco visible usan texto blanco sobre el tinte del tema calculado para texto blanco. El subrayado distingue el foco de teclado y la fecha actual conserva su borde.
- Los campos que usaban el selector del sistema admiten fecha ISO escrita en el calendario. La selección, Clear y la confirmación de una fecha escrita actualizan el borrador. Today usa la zona horaria del workspace.
- Los calendarios de consulta muestran fechas de solo lectura y mantienen sus controles actuales.
