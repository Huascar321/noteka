## MODIFIED Requirements

### Requirement: People con galería de referencia

Home People SHALL abrir Contacts y ofrecer Contacts/New/Updated/Check-Ins/Birthdays/Pipeline/Active Projects, encabezado y acciones reales. MUST presentar tarjetas compactas con foto original local y recorte explícito, icono, nombre, relaciones y empresa; conservar captura/apertura protegidas, teclado, temas, errores y cobertura. Load more SHALL abrir People desde Home y acumular contactos únicos desde la página People; una foto ausente usa espacio neutro sin atributos inventados ni solicitudes remotas.

#### Scenario: Galería offline y página siguiente
- **WHEN** se abre Contacts en la página People y se solicita otra página en claro u oscuro
- **THEN** las tarjetas mantienen identidad, orden acreditado y fotos locales, se añaden contactos únicos y la cobertura distingue los cargados del total

#### Scenario: Ancho estrecho o lectura fallida
- **WHEN** se estrecha el viewport o falla la consulta/lectura de foto
- **THEN** controles y tarjetas siguen accesibles sin overflow global, el error de consulta ofrece reintento y una imagen ausente no sustituye la identidad

### Requirement: Pies limpios y acciones de fila completas

Home y las páginas que reutilizan sus secciones SHALL omitir contadores/fechas de consulta al pie, Siguiente Tasks y el aviso técnico de Home. MUST ofrecer Load more y New page textuales como filas clickeables de ancho completo, conservar botones con borde, estados de carga y guardias de captura, y acumular páginas sin duplicar IDs en las páginas maestras. La cobertura sigue disponible en Opciones de vista.

#### Scenario: Continuar desde Home
- **WHEN** hay otra página y se activa Load more en cualquiera de las seis secciones de Home
- **THEN** se abre la página maestra mediante la navegación existente y se conserva la vista seleccionada

#### Scenario: Cargar desde el extremo de la fila
- **WHEN** hay otra página y se activa Load more cerca del borde derecho en una página maestra
- **THEN** el botón ejecuta una única lectura y acumula elementos sin duplicarlos; el espacio no se reserva para un contador técnico y al terminar las páginas desaparece Load more

#### Scenario: Captura de ancho completo
- **WHEN** se activa New page sin borde desde cualquier punto de su fila
- **THEN** se prepara el borrador mediante las guardias existentes, sin guardarlo; las acciones de creación con borde mantienen tamaño y estilo
