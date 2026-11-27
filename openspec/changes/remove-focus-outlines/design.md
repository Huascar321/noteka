# Design

## Decisions

- Centralizar la presentación del foco real mediante la modalidad existente. El puntero conserva los estados propios del control. El teclado añade una marca inferior de alto contraste, dentro del control o del campo de búsqueda.
- El título y el contenido del editor compartido indican la posición de escritura con el cursor de texto. Excluir ambas superficies de la marca inferior.
- El menú actúa sobre la selección de ProseMirror sin aplicar contorno, sombra ni fondo al bloque, incluidos los elementos de lista.
- Reservar los colores de acento para estados, acciones y destinos de arrastre. En el calendario, el teclado subraya el número y los días resaltados conservan texto blanco.
