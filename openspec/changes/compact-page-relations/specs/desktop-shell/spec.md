## ADDED Requirements

### Requirement: Resumen de Tags y People en Relations

La sección Relations SHALL mostrar como máximo dos cápsulas de cada grupo Tags y People y conservar su acción Add. Cuando haya más vínculos SHALL ofrecer un contador accesible que abra un panel flotante con todos los vínculos del grupo. El panel MUST permitir buscar y abrir destinos y desvincular cada fila mediante una acción independiente. Las páginas bloqueadas conservan el acceso de lectura.

#### Scenario: Vista compacta y lista completa
- **WHEN** un grupo de Relations tiene más de dos vínculos
- **THEN** se muestran dos cápsulas y el contador de vínculos restantes, y al abrirlo la lista completa queda contenida en un panel con scroll propio sin ampliar Relations

#### Scenario: Navegación y foco
- **WHEN** se busca una relación vinculada y se abre, o se cierra el panel con Escape
- **THEN** se usa la navegación existente al destino o se devuelve el foco al contador o a Add si el contador ya no aparece

#### Scenario: Altas, bajas y bloqueo
- **WHEN** se agregan o quitan vínculos, o se abre Relations en una página bloqueada
- **THEN** el resumen refleja los vínculos confirmados y se conserva el acceso de lectura con las reglas de edición existentes

#### Scenario: Desvinculación desde la lista completa
- **WHEN** se acciona la × de un tag o una persona en el panel +N
- **THEN** se quita ese vínculo con la operación local existente, se preservan el destino y el borrador, y la lista y el contador se actualizan sin exigir reabrir el panel para quitar otro vínculo

#### Scenario: Error al desvincular
- **WHEN** una revisión externa o un error impide quitar el vínculo
- **THEN** el panel informa el error y conserva la fila y el borrador

### Requirement: Resumen de Related pages en detalles

Los detalles de entidades SHALL aplicar el patrón compacto a Related pages. El panel MUST mostrar sólo los vínculos de ese grupo, admitir distintos tipos de página y permitir buscar, abrir o desvincular cada relación.

#### Scenario: Resumen y lista mixta
- **WHEN** Related pages tiene más de dos vínculos
- **THEN** muestra hasta dos cápsulas y un contador +N que abre el panel mixto, con los iconos del tipo de página y scroll propio

#### Scenario: Desvinculación de una página entrante
- **WHEN** se quita un vínculo desde Related pages, incluido un vínculo entrante
- **THEN** se confirma la desvinculación mediante la operación local y se actualizan el panel y el contador sin eliminar la página de origen ni guardar el borrador de Person

#### Scenario: Foco tras reducir el grupo
- **WHEN** se quitan suficientes vínculos para que desaparezca +N y luego se cierra el panel
- **THEN** el foco vuelve al primer vínculo visible o a una acción de Relations si ya no hay páginas relacionadas

### Requirement: Resumen de las propiedades multivalor de detalle

Los campos de vínculos y las propiedades editables que contienen varios valores SHALL mostrar hasta dos valores y ofrecer +N con la lista buscable y una acción independiente de retiro. MUST conservar las reglas de persistencia del campo y las restricciones de edición de la página.

#### Scenario: Vínculos y valores de texto
- **WHEN** se quita un proyecto, tag, interés o etiqueta de relación desde +N
- **THEN** el panel y la vista compacta se actualizan, se conserva el resto de los valores y el retiro emplea el flujo de guardado propio del campo

### Requirement: Inicio del editor vacío conciso

El editor vacío de Note y Task SHALL presentar las opciones de estructura sin el texto de ayuda sobre Enter. MUST conservar las opciones y el acceso al editor mediante el teclado existente.

#### Scenario: Abrir una página vacía
- **WHEN** se abre una Note o Task compatible con cuerpo vacío
- **THEN** están disponibles las opciones de inicio y Enter desde el título permite comenzar el cuerpo
