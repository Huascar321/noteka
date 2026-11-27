# Tasks

## 1. Relations

- [x] 1.1 Implementar el resumen acotado y la lista flotante reutilizando la superficie y las operaciones existentes.
- [x] 1.2 Verificar lista larga, foco, navegación, modificación y temas, y conservar capturas y trazas.
- [x] 1.3 Agregar la acción de desvincular por fila en People y Tags y verificar foco, bloqueo, errores y borradores.
- [x] 1.4 Reutilizar el resumen y el panel en Related pages de Person y verificar los grupos Tags y Related pages, incluidos los vínculos entrantes.
- [x] 1.5 Extender el resumen a los grupos y las propiedades multivalor de los demás detalles y verificar el retiro desde +N.
- [x] 1.6 Retirar la frase del editor vacío y verificar las opciones iniciales de Note y Task.

## Verification

- Build aprobado con cero diagnósticos de Svelte. OpenSpec estricto aprobado.
- Chromium y WebKit aprobaron 23 comprobaciones cada uno con una tarea sintética de 12 personas y 7 tags. Se comprobó el tamaño, el scroll, el foco, la búsqueda, la navegación, las altas y bajas, y la alternativa de contraste a 420 px.
- Pasaron los recorridos de relaciones, alineación y overlays en Chromium, incluido el acceso de lectura con una página bloqueada. Las capturas y trazas están en `output/playwright/compact-relations/`. La verificación visual se hizo en navegador.
- La acción × se verificó en Chromium y WebKit con desvinculaciones sucesivas, foco y persistencia. Pasaron 43 comprobaciones del selector de relaciones, 86 de alineación y 77 de overlays. Las capturas y trazas de este ajuste están en `output/playwright/relation-unlink/`.
- Person pasó 22 comprobaciones focales por motor en Chromium y WebKit, con notas, proyectos, tareas y tags sintéticos, navegación, desvinculación entrante, preservación del borrador y foco al reducir o vaciar el grupo. Pasaron 48 comprobaciones del selector, 86 de alineación y 77 de overlays en una repetición aislada. Capturas y trazas en `output/playwright/person-relations/`.
- La extensión a los detalles pasó 22 comprobaciones por motor en Chromium y WebKit. Se verificó el retiro de vínculos y valores, el guardado de Person, los campos de Note y Task, la lista de Goal Projects y la entrada al editor. Pasaron los recorridos de relaciones, contactos, editor de Task, Goal y adopción visual. Capturas y trazas en `output/playwright/detail-properties/`.
