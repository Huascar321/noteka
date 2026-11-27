## ADDED Requirements

### Requirement: Importar archivos para iconos

El núcleo SHALL validar el tipo PNG o SVG y el tamaño máximo de 1 MiB al importar un icono. Los bytes originales SHALL conservarse como adjunto local verificable.

#### Scenario: Imagen compatible o inválida

- **WHEN** se envía una imagen local para usar como icono
- **THEN** un PNG o SVG válido conserva sus bytes y el tipo de imagen. Un archivo no compatible se rechaza antes de publicarlo en el workspace
