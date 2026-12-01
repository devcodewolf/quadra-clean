# Quadra — plan de desarrollo y prompt para el agente

Nov 30, 2026 · @Raul

## Cómo usar este documento

Exporta este doc como Markdown y guárdalo en el repo como `docs/PLAN.md`. El agente (Claude Code, Antigravity u OpenCode) lo lee al empezar cada sesión junto con `AGENTS.md` y avanza fase a fase.

Prompt para la primera sesión, en la carpeta vacía del proyecto:

```text
Vamos a construir Quadra, una app de escritorio para Windows que analiza el espacio en disco (estilo SpaceMonger/WizTree) y ayuda a limpiar archivos de forma segura. Es para uso personal: se instalará en varios PCs míos y no se va a vender.

Lee docs/PLAN.md entero antes de hacer nada. Es el plan completo: alcance, stack, arquitectura, reglas de seguridad y fases.

Cómo trabajamos:
1. Una fase cada vez y, dentro de cada fase, un paso cada vez. No empieces el siguiente sin mi OK.
2. Antes de ejecutar algo que cambie estado (instalar paquetes, crear o borrar archivos fuera del código, tocar git), explícame qué vas a hacer y por qué.
3. No sé Rust ni Tauri: cuando escribas código Rust o de Tauri, explícame en 2-4 frases qué hace cada pieza y por qué está hecha así.
4. Al terminar cada paso: resume qué cambiaste, dime cómo validarlo (comando y qué debo ver) y espera mi confirmación.
5. Cuando confirme, haz commit con Conventional Commits y actualiza AGENTS.md (estado de fases y decisiones). No hagas push.
6. Cambios mínimos y quirúrgicos; nada de refactors que no pida.
7. Nunca borres archivos reales de mi PC durante el desarrollo: las pruebas de borrado se hacen solo en una carpeta de pruebas generada.
8. Si una versión de librería o un comando del plan ha cambiado, consulta la documentación oficial actual y avísame antes de desviarte del plan.

Empieza por la Fase 0. Si al leer el plan ves algo dudoso o mejorable, dímelo antes de empezar.
```

Para las sesiones siguientes basta con:

```text
Lee AGENTS.md y docs/PLAN.md. Seguimos por la Fase N, paso N.M. Mismas reglas de trabajo.
```

## Objetivo y alcance de la v1

La v1 de Quadra cubre cuatro cosas: escanear, ver qué ocupa (mapa y árbol), saber si es seguro borrarlo y limpiar con una revisión previa. Todo lo demás se deja para después.

**Entra en la v1**

- Inicio con las unidades del PC y un botón para elegir una carpeta.
- Escaneo en paralelo con progreso en vivo y botón de cancelar.
- Vistas Mapa (treemap), Árbol y Ambos, con navegación: entrar en una carpeta, subir y breadcrumb.
- Panel de detalles con el indicador "¿Es seguro borrarlo?" (Sí / Con cuidado / No) y el motivo.
- Indicador de seguridad también en cada bloque del mapa y cada fila del árbol.
- Sugerencias de limpieza automáticas en la barra lateral.
- Búsqueda y filtros básicos: nombre, extensión, tamaño mínimo y antigüedad.
- Cesta de limpieza, pantalla de revisión y borrado a la papelera (por defecto) o definitivo.
- Actualización de tamaños tras borrar, sin reescanear todo.
- Instalador de Windows para tus otros PCs.

**Simplificaciones que recomiendo (fuera de la v1)**

- Modo rápido NTFS (leer la MFT, como WizTree): queda como fase opcional al final. Necesita permisos de administrador y es la parte más compleja; el escaneo en paralelo ya es rápido.
- Historial de "Escaneos recientes": fuera. Obliga a guardar índices en disco; en la v1 solo se recuerda la última ruta.
- Integración con Steam: solo detectar juegos instalados y ofrecer "Desinstalar en Steam". Nada más.
- Buscador de duplicados, menú contextual del Explorador y actualizador automático: después de la v1.

**Añadidos que recomiendo (pequeños pero importantes)**

- No seguir enlaces simbólicos ni *junctions* al escanear. Windows tiene varias de serie y sin esto se cuenta espacio dos veces o se entra en bucles.
- Contar aparte las carpetas sin permiso de lectura ("N carpetas sin acceso") en lugar de fallar.
- Reescanear solo una carpeta, no todo el disco.
- Las reglas de protección se aplican en Rust al borrar, no solo en la interfaz.

**Objetivos de rendimiento (orientativos)**

El WebView2 de Windows ya usa por sí solo del orden de 80-150 MB repartidos en varios procesos, así que la cifra de RAM del diseño es optimista. Objetivo razonable: el proceso de Rust por debajo de unos 150 MB con 1-2 millones de archivos indexados y la interfaz siempre fluida. Las cifras reales se miden en la Fase 3 y se anotan en `AGENTS.md`.

## Stack y librerías

Tauri 2 con Rust para el trabajo pesado y Vue 3 + Tailwind 4 + shadcn-vue para la interfaz. Gestor de paquetes: pnpm. Las versiones se comprueban en la documentación oficial al instalar.

| Capa | Elección | Para qué |
| --- | --- | --- |
| Contenedor | Tauri 2 | Ventana, comunicación Rust ↔ Vue, instalador |
| Backend | Rust estable (toolchain MSVC) | Escáner, índice, reglas, borrado |
| UI | Vue 3 + TypeScript strict + Vite | Interfaz |
| Estilos | Tailwind CSS 4 con `@tailwindcss/vite` | Configuración en CSS con `@theme`, sin `tailwind.config.js` |
| Componentes | shadcn-vue (sobre Reka UI) | Botones, diálogos, tooltips, toggle group, checkbox, radio, inputs, menús |
| Iconos | lucide-vue-next | Iconos de trazo como en el diseño |
| Estado | Pinia | Vista activa, selección, cesta |
| Rutas | vue-router | Inicio, Escaneo, Revisión |
| Lista grande | @tanstack/vue-virtual | Árbol virtualizado |
| Treemap | Canvas 2D propio, sin librería | Rendimiento con miles de bloques |
| Tipos Rust → TS | tauri-specta | Genera los tipos de los comandos; Rust y Vue no se desincronizan |
| Fuentes | @fontsource (Inter, JetBrains Mono, Space Grotesk) | Fuentes locales, sin internet |
| Plugins Tauri | opener, dialog, window-state, store | Abrir en el Explorador y URLs, elegir carpeta, recordar ventana, ajustes |

**Crates de Rust**

- `jwalk` + `rayon`: recorrido del disco en paralelo.
- `lasso`: guarda cada nombre de archivo una sola vez (interner), clave para la RAM.
- `sysinfo`: lista de unidades con espacio total y libre.
- `trash`: enviar a la papelera de Windows.
- `windows`: llamadas puntuales a la API de Windows (tamaño y vaciado de la papelera).
- `keyvalues-parser`: leer los archivos `.vdf` y `.acf` de Steam.
- `serde`, `thiserror`, `parking_lot`; `tempfile` solo para tests.

Zod no hace falta para la comunicación con Rust porque tauri-specta ya da los tipos; úsalo solo si validas el JSON de ajustes.

## Arquitectura

Rust guarda el índice completo del disco y Vue solo pide lo que está en pantalla: los hijos de una carpeta o los rectángulos del mapa visible. Nunca se manda el árbol entero al frontend.

**Estructura de carpetas**

```text
quadra/
  docs/PLAN.md
  AGENTS.md
  src/                      Vue
    components/ui/          shadcn-vue
    components/             Treemap.vue, TreeView.vue, DetailsPanel.vue, SafetyBadge.vue, Suggestions.vue, TitleBar.vue
    views/                  HomeView.vue, ScanView.vue, CleanupView.vue
    stores/                 scan.ts, basket.ts, ui.ts
    lib/                    format.ts, colors.ts, bindings.ts (generado por tauri-specta)
  src-tauri/src/
    lib.rs                  registro de comandos y estado
    commands.rs             capa fina de comandos
    drives.rs               unidades
    scan/                   escáner, progreso, cancelación
    index/                  árbol compacto y consultas
    layout.rs               treemap squarified
    rules/                  categorías, seguridad, Steam, sugerencias
    delete.rs               papelera / definitivo con protecciones
```

**Índice en memoria**

Un `Vec<Node>` donde cada nodo ocupa pocos bytes: `parent`, `first_child` y `next_sibling` como `u32`, el nombre como clave del interner, `size: u64`, `files: u32`, y `kind`, `category` y `safety` como `u8`. Los tamaños se suman de abajo arriba al terminar y los hijos se ordenan por tamaño. Hay un solo escaneo activo, guardado en el estado de Tauri tras un `RwLock`. En la v1 se usa el tamaño lógico de los archivos.

**Comandos (Rust ↔ Vue)**

| Comando | Entrada | Devuelve |
| --- | --- | --- |
| `list_drives` | — | Unidades: letra, etiqueta, total, libre, sistema de archivos |
| `start_scan` | ruta, canal de eventos | Progreso cada \~100 ms (archivos, carpetas, bytes, ruta actual), fin con estadísticas o error |
| `cancel_scan` | — | — |
| `get_children` | nodo, offset, límite, orden | Hijos resumidos para el árbol |
| `get_treemap` | nodo, ancho, alto, profundidad (≤ 3), tamaño mínimo en px | Rectángulos listos para dibujar con id, nombre, tamaño, categoría y seguridad |
| `get_details` | nodo | Ruta, tamaño, archivos, fecha, categoría, seguridad + motivo, hijos más grandes, appid de Steam si lo hay |
| `search` | texto, filtros, límite | Nodos que coinciden con su ruta |
| `get_suggestions` | — | Sugerencias de limpieza con tamaño y motivo |
| `delete_items` | nodos, modo (papelera / definitivo) | Resultado por elemento; actualiza el índice |
| `reveal_in_explorer` | nodo | — |
| `open_steam_uninstall` | appid | Abre `steam://uninstall/<appid>` |

**Reglas de seguridad**

| Nivel | Ejemplos | Qué permite la app |
| --- | --- | --- |
| No | `C:\Windows`, `Program Files`, `Program Files (x86)`, `ProgramData`, `pagefile.sys`, `hiberfil.sys`, `swapfile.sys`, `System Volume Information`, la raíz de una unidad, carpetas de usuario o `AppData` enteras | No se puede añadir a la cesta. Explica la alternativa (Configuración de Windows, Liberador de espacio) |
| Sí | `node_modules` con `package.json` al lado, `%TEMP%`, cachés de navegadores, cachés de npm/pnpm/pip, la papelera | Se puede añadir y aparece en sugerencias |
| Con cuidado | Todo lo demás (por defecto), y los juegos de Steam con su botón propio | Se puede añadir tras revisarlo |

Regla de oro: `delete.rs` vuelve a comprobar la regla y que la ruta está dentro del escaneo antes de borrar, aunque la interfaz diga otra cosa.

**Categorías por extensión (colores del mapa)**

Vídeo, Imágenes, Audio, Documentos, Comprimidos, Aplicaciones, Desarrollo, Juegos, Sistema, Caché y Otros, con la paleta del diseño.

## Reglas de trabajo

Cada paso validado es un commit, y cada fase cerrada es un tag. `AGENTS.md` se actualiza en el mismo commit.

**Git**

- Rama `main` y un commit por paso validado, con Conventional Commits: tipo en inglés y descripción en español. Por ejemplo: `feat(scan): escáner en paralelo con jwalk`.
- Al cerrar una fase, tag `fase-N`. Al publicar el instalador, tag de versión `v1.0.0`.
- Sin push salvo que lo pidas.

**Comprobaciones antes de cada commit**

- `pnpm vue-tsc --noEmit`
- `cargo clippy` y `cargo test` en `src-tauri`
- `pnpm tauri dev` arranca sin errores

**Seguridad en pruebas**

- Los tests de Rust que borran usan carpetas temporales creadas con `tempfile`, nunca rutas reales.
- Un script `scripts/make-fixture` crea una carpeta de prueba en `%TEMP%\quadra-fixture` con `node_modules` falsos, vídeos de relleno, un `.zip` y una carpeta que imita un juego de Steam. Las pruebas manuales de borrado se hacen ahí.
- El primer borrado sobre una carpeta real solo se hace cuando tú lo confirmes de forma explícita.

**Mediciones**

Desde la Fase 3, cada cambio en el escáner o el índice anota en `AGENTS.md`: ruta, número de archivos, tiempo y RAM del proceso (Administrador de tareas).

## Fases

Son doce fases (0 a 11), más una opcional. Cada una termina con una validación que haces tú. Primero la interfaz con datos falsos y luego el motor, para que el aspecto quede fijado antes de lo difícil.

### Fase 0 — Esqueleto del proyecto

1. Comprobar requisitos: Rust con `rustup` (toolchain MSVC), Visual Studio Build Tools con "Desarrollo de escritorio con C++", WebView2 (viene con Windows 10/11), Node LTS y pnpm.
2. Crear el proyecto con `pnpm create tauri-app` (plantilla Vue + TypeScript). Identificador `dev.devcodewolf.quadra`.
3. Instalar Tailwind 4 con `@tailwindcss/vite` y definir en `@theme` los tokens de docs/DESIGN.md, con tema claro (crema) y oscuro.
4. Inicializar shadcn-vue y añadir `button`, `dialog`, `tooltip`, `toggle-group`, `checkbox`, `radio-group`, `input`, `dropdown-menu`, `scroll-area` y `progress`.
5. Fuentes locales con @fontsource y TypeScript en modo strict.
6. Crear `AGENTS.md` (plantilla más abajo), copiar `docs/PLAN.md`, `.gitignore` y `git init`.

Validación: `pnpm tauri dev` abre una ventana oscura con un botón de shadcn-vue. Commit: `chore: esqueleto Tauri 2 + Vue 3 + Tailwind 4 + shadcn-vue`.

### Fase 1 — Interfaz con datos de ejemplo

1. Ventana sin marco (`decorations: false`) con barra de título propia: zona para arrastrar y botones minimizar, maximizar y cerrar, con sus permisos en `capabilities`.
2. vue-router con Inicio, Escaneo y Revisión.
3. Layout de tres columnas (lateral, centro, detalles) y barra inferior, adaptable al ancho, con tema claro u oscuro según el sistema.
4. Componentes con datos de `src/mocks`: selector de vista Mapa / Árbol / Ambos, panel de detalles, indicador de seguridad, sugerencias y cesta. El mapa todavía puede ser estático.

Validación: navegar las tres pantallas, compararlas con el diseño y redimensionar la ventana. Commit por pantalla.

### Fase 2 — Unidades reales

1. `drives.rs` con `sysinfo` y comando `list_drives`.
2. Configurar tauri-specta para generar `bindings.ts`.
3. Inicio muestra las unidades reales; "Elegir carpeta" usa el plugin dialog.

Validación: los totales coinciden con el Explorador.

### Fase 3 — Escáner e índice (el corazón)

1. Estructura del índice e interner, con tests de un árbol pequeño hecho a mano.
2. Escáner con `jwalk` en un hilo aparte: no sigue *reparse points*, cuenta carpetas sin acceso, suma tamaños de abajo arriba y ordena hijos.
3. Progreso por canal cada \~100 ms y cancelación con un `AtomicBool`.
4. Pantalla de progreso con contador y botón cancelar.
5. Medir C: completo (tiempo y RAM) y anotarlo.

Validación: el total se acerca al "espacio usado" de C: (habrá diferencia por lo que no se puede leer sin administrador), cancelar responde al momento y la interfaz no se congela. Un commit por subpaso.

### Fase 4 — Vista Árbol

1. `get_children` paginado.
2. TreeView virtualizado: expandir y colapsar con carga bajo demanda, barra proporcional, orden por tamaño, nombre o fecha.
3. Breadcrumb y doble clic para entrar; teclado: flechas, Enter y Retroceso.

Validación: va fluido en carpetas con decenas de miles de hijos (por ejemplo `C:\Windows\WinSxS`).

### Fase 5 — Vista Mapa

1. `layout.rs` con el algoritmo squarified, con tests.
2. `get_treemap` con profundidad máxima 3 y agrupación en "Otros" de lo que no llega al tamaño mínimo en píxeles.
3. `Treemap.vue` en canvas: dibujo nítido con `devicePixelRatio`, tooltip al pasar el ratón, clic selecciona, doble clic entra con una animación corta y redibujo con `ResizeObserver`.
4. Vista Ambos: árbol y mapa sincronizados en la selección.

Validación: sin tirones al pasar el ratón ni parpadeo al redimensionar; seleccionar en el mapa marca la fila del árbol y al revés.

### Fase 6 — Detalles y seguridad

1. `rules/`: categorías por extensión y reglas Sí / Con cuidado / No con su motivo, con tests de tabla (ruta → nivel).
2. Detección de Steam: `libraryfolders.vdf` y `appmanifest_*.acf` para relacionar cada carpeta de juego con su appid.
3. Panel de detalles con el indicador, los hijos más grandes y las acciones.
4. Puntos de seguridad en el mapa y el árbol, con leyenda.

Validación: Windows sale como No, `node_modules` como Sí, y un juego de Steam como Con cuidado con el botón "Desinstalar en Steam".

### Fase 7 — Búsqueda y filtros

1. `search` en Rust sobre el índice: el nombre contiene, extensión, tamaño mínimo y "sin modificar desde".
2. Barra de búsqueda con Ctrl+K y resultados navegables.

Validación: buscar vídeos de más de 1 GB responde sin bloquear la interfaz.

### Fase 8 — Cesta y borrado ⚠

1. Store de la cesta y pantalla de Revisión: casillas, total a liberar y barra antes/después.
2. `delete.rs`: papelera con `trash` y borrado definitivo, ambos tras volver a comprobar reglas y ruta. Resultado por elemento.
3. Restar los tamaños borrados en el índice, sin reescanear.
4. Diálogo de confirmación adicional para el borrado definitivo.
5. Botón "Desinstalar en Steam" que abre `steam://uninstall/<appid>`.

Validación, solo sobre `%TEMP%\quadra-fixture`: borrar a la papelera y verlo allí, comprobar que los totales bajan, e intentar borrar algo marcado como No para ver que Rust lo rechaza. El agente avisa y espera tu OK antes del primer borrado real.

### Fase 9 — Sugerencias de limpieza

1. `get_suggestions`: `node_modules` agrupados, temporales y cachés, descargas sin modificar en más de 90 días, instaladores en Descargas y papelera.
2. Lista lateral con "Añadir a la cesta".

Validación: cada sugerencia coincide con lo que se ve en el mapa.

Nota: se usa la fecha de modificación porque Windows no siempre actualiza la de último acceso.

### Fase 10 — Pulido

1. Estados vacíos, errores y carga.
2. Atajos: Supr para añadir a la cesta, Alt+← para atrás y Ctrl+K para buscar.
3. Recordar tamaño y posición de la ventana (window-state).
4. Ajustes mínimos con el plugin store: tema (Claro, Oscuro o Sistema), rutas excluidas y modo de borrado por defecto.
5. Icono con `pnpm tauri icon` y repaso final de rendimiento.

### Fase 11 — Instalador

Ver "Instalar en otros PCs" más abajo. Validación: instalarlo en otro PC tuyo y escanear allí.

### Fase 12 (opcional) — Modo rápido NTFS

1. Leer la MFT de la unidad con un crate de NTFS. Requiere administrador.
2. Botón "Escaneo rápido (administrador)" que relanza la app elevada.
3. Comparar totales y tiempo con el escaneo normal y anotarlo.

## Plantilla de AGENTS.md

El agente crea este archivo en la Fase 0 y lo actualiza en cada commit.

```markdown
# AGENTS.md — Quadra

## Qué es
Analizador y limpiador de disco para Windows, de uso personal. Plan completo en docs/PLAN.md.

## Stack
Tauri 2 · Rust · Vue 3 + TypeScript strict · Vite · Tailwind CSS 4 · shadcn-vue · Pinia · pnpm

## Comandos
- Desarrollo: pnpm tauri dev
- Tipos: pnpm vue-tsc --noEmit
- Rust: cargo clippy y cargo test (en src-tauri)
- Instalador: pnpm tauri build
- Carpeta de pruebas: scripts/make-fixture

## Reglas para agentes
- Una fase y un paso cada vez; esperar el OK del usuario antes de seguir.
- Explicar antes de cualquier cambio de estado; explicar brevemente el código Rust/Tauri.
- Commit por paso validado (Conventional Commits, descripción en español). Sin push.
- Cambios mínimos; sin refactors no pedidos.
- Nunca borrar archivos reales en pruebas: solo tempdir o %TEMP%\quadra-fixture.
- Las protecciones de borrado viven en Rust (rules/, delete.rs) y no se relajan sin permiso explícito.

## Arquitectura
Rust guarda el índice; Vue pide solo lo visible (get_children, get_treemap).
Carpetas clave: src/components, src/stores, src-tauri/src/{scan,index,rules}, layout.rs, delete.rs.

## Estado de fases
| Fase | Estado | Tag | Notas |
|---|---|---|---|
| 0 Esqueleto | pendiente | | |
| 1 UI con datos de ejemplo | pendiente | | |
| 2 Unidades | pendiente | | |
| 3 Escáner e índice | pendiente | | |
| 4 Árbol | pendiente | | |
| 5 Mapa | pendiente | | |
| 6 Detalles y seguridad | pendiente | | |
| 7 Búsqueda | pendiente | | |
| 8 Cesta y borrado | pendiente | | |
| 9 Sugerencias | pendiente | | |
| 10 Pulido | pendiente | | |
| 11 Instalador | pendiente | | |
| 12 Modo NTFS (opcional) | pendiente | | |

## Decisiones
- AAAA-MM-DD — decisión — motivo

## Mediciones
| Fecha | Ruta | Archivos | Tiempo | RAM proceso |
|---|---|---|---|---|
```

## Instalar en otros PCs

`pnpm tauri build` genera un instalador `.exe` (NSIS) que copias e instalas en cualquier PC tuyo. Para uso personal no hace falta firmar el código ni montar un actualizador.

1. En `tauri.conf.json`: `bundle.targets` con `["nsis"]` y `installMode` `currentUser`, así no pide administrador al instalar.
2. WebView2: el modo por defecto lo descarga si falta. Si algún PC no tiene internet, usa `embedBootstrapper` o `offlineInstaller`.
3. El instalador sale en `src-tauri/target/release/bundle/nsis/`. Cópialo por USB, carpeta compartida o una release privada de GitHub.
4. Al no estar firmado, SmartScreen mostrará "Windows protegió su PC". Pulsa "Más información" y "Ejecutar de todos modos". Es normal en apps no firmadas.
5. Para una versión nueva: sube `version` en `tauri.conf.json` y `package.json`, compila, crea el tag `vX.Y.Z` e instala encima; se conservan los ajustes.
6. Los ajustes se guardan en `%APPDATA%\dev.devcodewolf.quadra`. Se desinstala desde Configuración → Aplicaciones.

Opcional más adelante: un workflow de GitHub Actions con `tauri-action` que compile el instalador al crear un tag.
