## ADDED Requirements

### Requirement: Menciones de notas en bloques de texto

El editor de Tasks y Notes SHALL ofrecer un selector de notas del workspace cuando se escribe `@` al inicio de una palabra. El selector MUST admitir teclado y puntero, y el enlace representado SHALL identificar la nota por UUID.

#### Scenario: Insertar una mención

- **WHEN** el usuario escribe `@`, filtra por un término y elige una nota
- **THEN** el editor reemplaza la consulta por un enlace interno cuyo destino se guarda con el documento

#### Scenario: Abrir una mención guardada

- **WHEN** el usuario activa un enlace de mención guardado
- **THEN** Noteka abre la nota original a través de la navegación del workspace
