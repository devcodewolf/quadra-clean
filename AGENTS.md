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
- 2026-12-01 — Usar `@lucide/vue` (instalado por `shadcn-vue@2.9.0`) en lugar de `lucide-vue-next` — nuevo nombre oficial del paquete de Lucide 1.x compatible con `shadcn-vue`.
- 2026-12-01 — Adelantar `git init` y `AGENTS.md` tras el paso 0.4 — permite hacer commits incrementales desde las subfases de Fase 0.

## Mediciones
| Fecha | Ruta | Archivos | Tiempo | RAM proceso |
|---|---|---|---|---|
