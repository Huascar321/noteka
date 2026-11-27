# Design

## Decisions

- `NoteFields.url` es opcional, validado como HTTP(S) por Rust. Ausencia usa el snapshot previo; cadena vacía representa un borrado explícito del valor mostrado. La edición usa el guardado normal de Notes.
- El selector usa el atributo `language` existente. Sin atributo, la presentación sigue Preferences. Plain Text es una elección explícita. Los lenguajes desconocidos se conservan.
- Lowlight se carga localmente al encontrar un bloque de código. Las decoraciones de ProseMirror muestran resaltado sin guardar tokens. La detección muestrea texto acotado y sólo se ejecuta si está habilitada.
- El editor sigue proyectando las tablas Markdown importadas como tablas. Los demás bloques de código usan el selector de lenguaje. [CodeBlock de Tiptap](https://tiptap.dev/docs/editor/extensions/nodes/code-block) · [Lowlight](https://github.com/wooorm/lowlight)
