# Design

## Decisions

- Compartir el checkbox entre las filas de Tasks y las listas de tareas vinculadas. Doing usa `aria-checked="mixed"`, el tinte de la acción primaria y un guion blanco.
- To Do muestra el cuadrado vacío. Done usa el mismo tinte de la acción primaria que Doing y se distingue por el check blanco. Activar Doing marca la tarea como Done.
