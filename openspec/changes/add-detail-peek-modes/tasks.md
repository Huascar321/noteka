# Tasks

## 1. Presentation and navigation

- [x] 1.1 Implementar menú compartido, iconos y preferencia validada con error recuperable; verificar compilación, teclado y persistencia, y documentar el ámbito global.
- [x] 1.2 Integrar panes de detalle persistentes Side/Center/Full/New tab y captura de todos los tipos conservando editor/contexto; verificar aperturas, cambios con undo y scroll en corpus sintético.
- [x] 1.3 Integrar guardias, cierre agregado, foco/atajos y restauración de origen; verificar cancelar, descartar, fallo/reintento, pestañas inactivas y cierre de workspace/host con UI y CLI reales.

## 2. Integration

- [x] 2.1 Revisar ambos temas, 420px, movimiento reducido e indicadores simultáneos; registrar evidencia/límites, actualizar guías/plan y validar build y OpenSpec estricto.
- [x] 2.2 Diferenciar el icono de cierre de Side peek del de Center peek y verificar el cierre protegido en Chromium y WebKit. Capturas y trazas en `output/playwright/peek-close-icons/`.
- [x] 2.3 Mantener la atenuación del fondo de Center peek al mover el puntero y verificar el cierre desde el fondo en ambos temas y a 420 px con Chromium y WebKit. Capturas y trazas en `output/playwright/center-peek-backdrop/`.
- [x] 2.4 Sincronizar el desvanecimiento de Center peek y su fondo durante el cierre. Chromium y WebKit verificaron la salida en ambos temas, el movimiento reducido y la continuidad de la vista de origen. Capturas y trazas en `output/playwright/center-peek-close/`.
- [x] 2.5 Agregar Back después de abrir una página vinculada desde las propiedades de Task o Note. Chromium y WebKit verificaron regreso, posición, foco, guardias y conservación del borrador en los cuatro modos. Capturas y trazas en `output/playwright/relation-back/`.
- [x] 2.6 Usar el material secundario compartido en Back y verificar que la base sobre portadas conserve su opacidad en reposo y hover en tema claro y oscuro. Capturas y trazas en `output/playwright/relation-back-style/`.
