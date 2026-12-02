# AGENTS.md — Quadra

## Qué es
Analizador y limpiador de disco para Windows, de uso personal. Plan completo en docs/PLAN.md.

## Stack
Tauri 2 · Rust · Vue 3 + TypeScript strict · Vite · Tailwind CSS 4 · shadcn-vue · Pinia · pnpm

## Comandos
- Desarrollo: `pnpm tauri dev`
- Tipos: `pnpm vue-tsc --noEmit`
- Rust: `cargo clippy` y `cargo test` (en `src-tauri`)
- Instalador: `pnpm tauri build`
- Carpeta de pruebas: `scripts/make-fixture`

## Reglas para agentes
- Una fase y un paso cada vez; esperar el OK del usuario antes de seguir.
- Explicar antes de cualquier cambio de estado; explicar brevemente el código Rust/Tauri.
- Commit por paso validado (Conventional Commits, descripción en español). Sin push.
- Cambios mínimos; sin refactors no pedidos.
- Nunca borrar archivos reales en pruebas: solo tempdir o `%TEMP%\quadra-fixture`.
- Las protecciones de borrado viven en Rust (`rules/`, `delete.rs`) y no se relajan sin permiso explícito.

## Arquitectura
Rust guarda el índice; Vue pide solo lo visible (`get_children`, `get_treemap`).
Carpetas clave: `src/components`, `src/stores`, `src-tauri/src/{scan,index,rules}`, `layout.rs`, `delete.rs`.

## Estado de fases
| Fase | Estado | Tag | Notas |
|---|---|---|---|
| 0 Esqueleto | completada | fase-0 | Tauri 2 + Vue 3 + Tailwind 4 + shadcn-vue + @fontsource + TS strict |
| 1 UI con datos de ejemplo | completada | fase-1 | TitleBar sin marco, vue-router, Pinia, tema sistema/oscuro/crema y 3 vistas con mocks |
| 2 Unidades | completada | fase-2 | `drives.rs` (sysinfo 0.40), `tauri-specta` -> `bindings.ts`, Inicio real + `plugin-dialog` |
| 3 Escáner e índice | completada | fase-3 | Índice 40 B/nodo (`lasso`), escáner paralelo `rayon` + `read_dir`, progreso/cancelación y RAM real |
| 4 Árbol | completada | fase-4 | `get_children` paginado, `TreeView` virtualizado (`@tanstack/vue-virtual`), breadcrumb, teclado y ratón |
| 5 Mapa | completada | fase-5 | `layout.rs` squarified, `get_treemap`, `Treemap.vue` en Canvas 2D nítido y vista Ambos sincronizada |
| 6 Detalles y seguridad | completada | fase-6 | `rules/` + Steam, `get_details`, `reveal_in_explorer`, puntos de seguridad, menú contextual y breadcrumb colapsable |
| 7 Búsqueda | completada | fase-7 | Comando `search` asíncrono sobre el índice, `Ctrl+K`, filtros rápidos y resultados navegables |
| 8 Cesta y borrado | completada | fase-8 | `scripts/make-fixture.ps1`, `delete.rs` (`trash` + definitivo con protecciones), resta en índice y `CleanupView` real |
| 9 Sugerencias | completada | fase-9 | `suggestions.rs`, `get_suggestions` asíncrono y panel real `Suggestions.vue` con "Añadir a la cesta" |
| 10 Pulido | completada | fase-10 | Renombrado a QuadraClean, `window-state`, `plugin-store` (tema/borrado/exclusiones), atajo `Supr` e icono propio |
| 11 Instalador | completada | fase-11, v1.0.0 | Instalador NSIS `currentUser` (español) `QuadraClean_1.0.0_x64-setup.exe` (2,79 MiB) |
| 12 Modo NTFS (opcional) | pendiente | | |

## Decisiones
- 2026-12-01 — Usar `@lucide/vue` (instalado por `shadcn-vue@2.9.0`) en lugar de `lucide-vue-next` — nuevo nombre oficial del paquete de Lucide 1.x compatible con `shadcn-vue`.
- 2026-12-01 — Adelantar `git init` y `AGENTS.md` tras el paso 0.4 — permite hacer commits incrementales desde las subfases de Fase 0.
- 2026-12-01 — Usar `tauri-specta =2.0.0-rc.29`, `specta =2.0.0-rc.28` y `specta-typescript =0.0.15` con `#[specta(type = specta_typescript::Number)]` para campos `u64` de bytes — versiones compatibles con Tauri 2 y exportación explícita sin pérdida de precisión hasta 9 PB.
- 2026-12-01 — Formatear tamaños en unidades binarias (base 1024) en `src/lib/format.ts` — coincide con los totales mostrados por el Explorador de Windows.
- 2026-12-01 — Sustituir `jwalk` por recorrido paralelo directo con `rayon` + `std::fs::read_dir` y `opt-level = 2` en `[profile.dev]` — evita dobles llamadas al SO y reduce el escaneo de `C:\` (3,28 M archivos) de 1 min 24 s a 9,3 s.

## Mediciones
| Fecha | Ruta | Archivos | Tiempo | RAM proceso |
|---|---|---|---|---|
| 2026-12-01 | `C:\` | 3.281.509 (+532.401 carpetas) | 9,3 s | 233–259 MB |
