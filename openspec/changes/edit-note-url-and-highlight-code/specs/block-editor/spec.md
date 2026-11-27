## ADDED Requirements

### Requirement: Lenguaje del bloque de código

Cada bloque Code SHALL permitir elegir un lenguaje o Plain Text. SHALL resaltar los lenguajes compatibles en ambos temas y conservar el lenguaje elegido al guardar. Preferences SHALL permitir activar la detección local en bloques sin lenguaje explícito.

#### Scenario: Selección explícita

- **WHEN** el usuario elige SQL y guarda
- **THEN** el bloque conserva SQL y su resaltado al reabrir, sin cambios en el texto del código

#### Scenario: Detección local

- **WHEN** se habilita la detección y un bloque sin lenguaje contiene código reconocible
- **THEN** el editor muestra el lenguaje estimado y el resaltado sin enviar contenido ni modificar el documento

#### Scenario: Texto plano

- **WHEN** el usuario elige Plain Text o la detección carece de evidencia suficiente
- **THEN** el código permanece editable y legible en texto plano
