## 1. Implementación

- [x] 1.1 Revisar y corregir textos visibles, nombres accesibles y mensajes generados por las operaciones.
- [x] 1.2 Revisar referencias de pruebas, identificadores y presentación de etiquetas preexistentes.

## 2. Verificación

- [x] 2.1 Comprobar creación inválida y válida, contenido del usuario y compilación de la aplicación.

## Verification

- Se reprodujo la creación de una tarea sin título en la interfaz compilada con el núcleo Rust y SQLite. La validación devolvió `The title must be between 1 and 4,096 bytes.`. El mismo borrador se guardó con su título original en español.
- Build y comprobación Svelte aprobados. Las suites de Rust de núcleo, CLI, proveedores y MCP pasaron 383 pruebas (16 omitidas según su configuración). Las pruebas focales de frontend pasaron 51 casos, más los recorridos de arranque y tablero. Se verificaron la presentación de la propiedad Title heredada y la conservación de nombres de propiedades del usuario.
- Se revisaron literales de componentes Svelte, TypeScript y fuentes Rust. Los alias de búsqueda, marcadores de imports antiguos, códigos de protocolo y contenido importado se conservan. La evidencia del formulario está en `output/playwright/english-app-copy/`.
