## MODIFIED Requirements

### Requirement: Detalle de Note con propiedades locales y cuerpo protagonista

Una Note normal SHALL presentar icono y título editables, Tag/URL/Favorite/Type compactos y relaciones locales antes del cuerpo. Type y Favorite MUST editar el payload local. Type SHALL usar el menú de propiedades compartido con las tareas; Tag y las relaciones MUST abrir los originales con guardias existentes. URL SHALL poder editarse localmente. Sin valor local, SHALL mostrar el valor importado disponible. Una edición o un borrado SHALL preservar el snapshot de origen. Inbox, procedencia y snapshot completo SHALL quedar accesibles en View details sin duplicar snapshots como controles vigentes. Goal/Milestone y Task MUST conservar su composición propia, sin migraciones ni writes al abrir.

#### Scenario: Referencia importada y edición local
- **WHEN** se abre una Note importada y se cambia URL, Type o Favorite
- **THEN** los controles representan el payload local pendiente, el snapshot original sigue en View details y navegar a un tag o proyecto exige resolver Guardar/Descartar/Cancelar

#### Scenario: Ausencias y variantes
- **WHEN** falta URL o una relación o se abre Goal/Milestone, Task o formato desconocido
- **THEN** la Note muestra ausencia real sin inventar destinos; las variantes conservan sus controles y los documentos desconocidos siguen recuperables sin conversión

#### Scenario: Temas y ancho estrecho
- **WHEN** se abre la Note en cualquiera de los temas o a 420 px
- **THEN** título, propiedades, relaciones y cuerpo permanecen accesibles sin overflow global y los bloques de código conservan scroll propio

#### Scenario: Propiedades repetidas del export
- **WHEN** una Note acreditada de la base Notes contiene el prefijo reconocido y un primer párrafo plano de metadata con al menos tres coincidencias exactas y sólo nombres admitidos
- **THEN** el párrafo se presenta en View details y se recompone íntegro al editar; nombres desconocidos, valores contradictorios, marcas o texto ambiguo permanecen en el cuerpo

#### Scenario: Etiquetas en una nota nueva

- **WHEN** se eligen o se quitan etiquetas en un borrador de Note y se activa Save
- **THEN** las etiquetas finales se crean con la Note en la misma transacción, y si alguna relación falla se conserva el borrador completo

#### Scenario: Cambiar Type con teclado

- **WHEN** se abre Type y se elige una categoría con las flechas y Enter
- **THEN** el menú respeta el patrón de Status y Priority, muestra la categoría elegida y devuelve el foco al disparador

#### Scenario: Iconos de las opciones de Type

- **WHEN** se abre el menú Type
- **THEN** cada categoría SHALL mostrar su icono a la izquierda del nombre, No type SHALL mostrar un círculo y la opción seleccionada SHALL conservar su indicador a la derecha
