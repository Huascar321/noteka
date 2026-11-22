## MODIFIED Requirements

### Requirement: Textos de interfaz en inglés

El escritorio SHALL presentar sus etiquetas, botones, nombres accesibles,
estados vacíos, ayuda y mensajes propios en inglés. MUST preservar contenidos,
títulos, valores importados e identidades del workspace en su idioma original;
la traducción de presentación no convierte valores persistentes ni altera
contratos del núcleo. Las validaciones y los diagnósticos propios de Noteka MUST estar en inglés en el punto donde se generan.

#### Scenario: Interfaz y contenido en distintos idiomas
- **WHEN** se abren Home, secciones, buscadores, Settings, editor y herramientas sobre datos con títulos en español
- **THEN** los controles propios se muestran en inglés y los títulos/contenidos conservan sus valores originales

#### Scenario: Guardias conservadas
- **WHEN** una navegación o cierre requiere resolver un borrador o falla una operación
- **THEN** las acciones Save and continue, Discard y Cancel mantienen las guardias y el buffer, con estado de interfaz en inglés y diagnóstico disponible

#### Scenario: Título de tarea vacío

- **WHEN** se intenta guardar una tarea con el título vacío
- **THEN** la interfaz muestra en inglés el requisito de longitud, conserva el borrador y permite corregirlo
