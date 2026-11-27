# Tasks

- [x] 1.1 Revisar los 54 casos y validar el plan completo contra una restauración.
- [x] 1.2 Aplicar la normalización atómica y verificar integridad, orden y vínculos.
- [x] 2.1 Retirar el panel de notas nativas y usar el campo Project de Task con selección múltiple para Notes.
- [x] 2.2 Verificar Project y People en borradores y notas guardadas, con capturas.
- [x] 2.3 Alinear la cápsula de un proyecto con su etiqueta y reutilizar los chips de People cuando hay varios proyectos.
- [x] 2.4 Usar chips de Projects incluso con un único vínculo.

## Verification

- Las 54 notas de revisión coincidieron con el Markdown original. Se retiró
  también una segunda cabecera, corroborada en el CSV. La restauración aislada
  verificó rollback ante un conflicto de revisión. El workspace pasó integridad,
  comparación de bloques, orden, vínculos, adjuntos y búsqueda después de
  normalizar 197 Notes y recuperar 57 URLs.
- Chromium y WebKit comprobaron Add project y Add person con el mismo estilo,
  selección, +N, desvinculación, persistencia, Page info y ancho de 420 px.
  Capturas y trazas en `output/playwright/note-native-relations/`.
- Chromium y WebKit verificaron la altura de 32 px, el centrado, la separación
  entre icono y texto, los chips con ×, el acceso +N y el guardado.
  Capturas y trazas en `output/playwright/note-project-alignment/`.
- Chromium y WebKit verificaron que un proyecto tiene el mismo estilo de chip
  que People y conserva edición con varios vínculos. Evidencia en
  `output/playwright/note-relation-rows/`.
