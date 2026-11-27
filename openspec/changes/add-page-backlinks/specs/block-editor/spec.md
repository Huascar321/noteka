## ADDED Requirements

### Requirement: Consultar menciones entrantes guardadas

El núcleo SHALL resolver por UUID los enlaces a Notes y Tasks y consultar los documentos guardados que referencian el destino. La consulta SHALL devolver una fila por página activa de origen y permitir recorrer todas las filas sin modificar documentos.

#### Scenario: Encontrar menciones anteriores y repetidas

- **WHEN** varias notas o tareas guardadas mencionan una página, incluso desde bloques anidados
- **THEN** la consulta incluye sus títulos vigentes, muestra una sola fila por origen y excluye texto literal con la misma URI

#### Scenario: Guardar o quitar una mención

- **WHEN** se guarda una mención, se quita del contenido o se archiva la página de origen
- **THEN** la próxima consulta refleja el cambio a partir de los documentos guardados
