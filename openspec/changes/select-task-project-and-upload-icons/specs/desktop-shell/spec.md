## ADDED Requirements

### Requirement: Proyecto en un borrador de Task

Una Task nueva SHALL permitir seleccionar, reemplazar o quitar un Project en el borrador. Guardar SHALL persistir la selección junto con la Task.

#### Scenario: Elegir proyecto antes del primer guardado

- **WHEN** se elige un proyecto desde una tarea sin guardar
- **THEN** el campo indica la selección y el vínculo se crea al guardar la tarea

### Requirement: Iconos de archivo local

El selector de iconos SHALL admitir PNG y SVG locales. En Tasks, tanto el icono como el texto Add icon MUST abrir el mismo selector.

#### Scenario: Elegir un icono propio

- **WHEN** se abre Add icon, se selecciona una imagen válida y se guarda la página
- **THEN** la imagen se previsualiza y el detalle conserva el icono al volver a abrirlo

#### Scenario: Quitar un icono personalizado

- **WHEN** se elige Remove icon y se guarda la página
- **THEN** el detalle vuelve a la figura predeterminada y el adjunto original se conserva en el workspace
