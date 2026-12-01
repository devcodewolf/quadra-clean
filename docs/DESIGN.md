# DESIGN.md — Quadra

Guía de estilo de Quadra para aplicarla con Tailwind CSS 4 y shadcn-vue. Hay dos temas: **oscuro** (el del diseño original) y **claro en tono crema / blanco roto**, nunca blanco puro. Por defecto la app sigue el tema del sistema, y el usuario puede elegir Claro, Oscuro o Sistema en Ajustes.

## Principios

- Calma y legibilidad: el color lo pone el contenido (el mapa), no la interfaz. Los paneles son neutros.
- Ni blanco puro (`#FFFFFF`) ni negro puro (`#000000`) en ningún tema.
- Separar con bordes finos y cambios de fondo, no con sombras. En el tema claro, sombra suave solo en diálogos y menús.
- Los colores que deben distinguirse (seguridad, categorías) también cambian de luminosidad, no solo de tono.
- Contraste mínimo 4,5:1 para texto normal y 3:1 para texto de 24 px o más.
- En los componentes nunca se escriben colores hex: siempre los tokens de este documento.

## Tipografía

| Uso | Fuente | Pesos | Notas |
|---|---|---|---|
| Interfaz y texto | Inter | 400, 500, 600 | Fuente base |
| Títulos y nombre de la app | Space Grotesk | 500, 600 | `letter-spacing: -0.02em` en tamaños grandes |
| Tamaños, rutas, cifras, atajos | JetBrains Mono | 400, 500 | Siempre con `tabular-nums` |

Se instalan en local con `@fontsource/inter`, `@fontsource/space-grotesk` y `@fontsource/jetbrains-mono`; la app no depende de internet.

| Token | Tamaño / línea | Uso |
|---|---|---|
| `text-label` | 11 / 16, mayúsculas, `tracking 0.08em`, 600 | Títulos de sección de los paneles |
| `text-xs` | 12 / 16 | Metadatos, leyendas, barra de estado |
| `text-sm` | 13 / 20 | Filas del árbol, botones secundarios |
| `text-base` | 14 / 20 | Texto general |
| `text-lg` | 15 / 22 | Barra de título |
| `text-xl` | 20 / 28 | Subtítulos |
| `text-2xl` | 24 / 30, Space Grotesk | Nombre del elemento en Detalles |
| `text-3xl` | 26 / 32, Space Grotesk | Cabecera de la vista (C:\) |
| `text-4xl` | 34–40 / 1.1, Space Grotesk | Inicio y "Vas a liberar" |

## Espaciado, radios y tamaños

- Base de 4 px: 4, 8, 12, 16, 20, 24, 32, 40, 56.
- Radios: 6 px para bloques del mapa, 8 px para chips y filas, 10 px para botones e inputs (`--radius`), 12 px para tarjetas y paneles, 16 px para las tarjetas del Inicio.
- Barra de título: 44 px de alto. Botones: 36 px (barra de herramientas), 40 px (secundarios), 44 px (acción principal).
- Columnas de la vista principal: lateral 240–260 px, detalles 300 px, centro flexible.
- Iconos: lucide, 16 px, trazo 1.5.

## Colores — interfaz

| Token | Oscuro | Claro (crema) | Uso |
|---|---|---|---|
| `background` | `#0B0E13` | `#F6F2EA` | Fondo de la ventana y del centro |
| `sidebar` | `#0D1116` | `#EFEAE0` | Barra lateral y panel de detalles |
| `titlebar` | `#0E1218` | `#ECE6DA` | Barra de título y barra inferior |
| `card` | `#12161D` | `#FBF8F2` | Tarjetas, inputs, segmentado |
| `surface-2` | `#171C25` | `#F1ECE2` | Celdas de estadísticas, hover de filas |
| `border` | `#1E2530` | `#E2DBCD` | Bordes y separadores |
| `border-strong` | `#2A3240` | `#D3CABA` | Bordes de inputs y tarjetas seleccionadas |
| `foreground` | `#E6EAF0` | `#1F1D1A` | Texto principal |
| `text-secondary` | `#B7C0CC` | `#4A4640` | Texto de apoyo, leyendas |
| `muted-foreground` | `#8C96A5` | `#6E685E` | Metadatos, placeholders |
| `primary` (acento) | `#7DD3FC` | `#1F6A9E` | Botón principal, enlaces, unidad activa |
| `primary-foreground` | `#0B0E13` | `#FBF8F2` | Texto sobre el acento |
| `ring` | `#7DD3FC` | `#1F6A9E` | Foco del teclado |

En el tema claro el acento es un azul más profundo, porque el celeste del oscuro no tendría contraste sobre crema.

## Colores — seguridad

| Nivel | Token | Oscuro | Claro | Fondo suave oscuro | Fondo suave claro |
|---|---|---|---|---|---|
| Sí | `safe` | `#7EE0B5` | `#23704F` | `rgb(126 224 181 / 0.10)` | `#E1EEE4` |
| Con cuidado | `care` | `#F2C46D` | `#8A560C` | `rgb(242 196 109 / 0.10)` | `#F4E7CF` |
| No | `danger` | `#F28B82` | `#B5443A` | `rgb(242 139 130 / 0.10)` | `#F5E0DB` |

`danger` es también el `destructive` de shadcn-vue. En el indicador de tres niveles, el nivel activo usa el color sólido con el texto en `background`, y los inactivos usan `surface-2` con `muted-foreground`.

## Colores — categorías del mapa

Los bloques del mapa usan siempre texto oscuro encima (`tile-foreground`): `#0B0E13` en el tema oscuro y `#1F1D1A` en el claro. En el tema claro los tonos son algo más profundos para que se lean sobre crema.

| Categoría | Token | Oscuro | Claro |
|---|---|---|---|
| Aplicaciones | `cat-apps` | `#6FA8FF` | `#5E92E6` |
| Juegos | `cat-games` | `#B49CFF` | `#9C84F0` |
| Sistema | `cat-system` | `#8A93A3` | `#9AA1AC` |
| Vídeo | `cat-video` | `#F29E6D` | `#E8895A` |
| Caché | `cat-cache` | `#A9C46C` | `#97B058` |
| Desarrollo | `cat-dev` | `#4FD1B5` | `#3DB89C` |
| Comprimidos | `cat-archive` | `#E8C35A` | `#D9AE3F` |
| Imágenes | `cat-image` | `#F27FAE` | `#E2729F` |
| Audio | `cat-audio` | `#5FD0D9` | `#3FB0BA` |
| Documentos | `cat-docs` | `#D9C9A3` | `#CBB88C` |
| Otros | `cat-other` | `#B3BAC4` | `#D3CCBF` |

Para distinguir subcarpetas de una misma categoría dentro del mapa, se varía la luminosidad ±6 % sobre el color base, calculado en código y nunca escrito a mano.

## Detalles de componentes

- **Treemap**: 3 px de hueco entre bloques (se ve el fondo), radio 6 px. El bloque seleccionado lleva un anillo interior: 2 px de `foreground` por fuera y 2 px de `background` por dentro. Al pasar el ratón, `brightness(1.08)`.
- **Punto de seguridad**: círculo de 8 px con un anillo de 2 px del color `background`, para que se vea sobre cualquier bloque.
- **Filas del árbol**: 32–34 px de alto, hover en `surface-2`, seleccionada en `surface-2` con el texto en 600.
- **Barras de proporción**: 6 px de alto, pista en `surface-2`, relleno con el color de la categoría.
- **Botón principal**: fondo `primary`, texto `primary-foreground`, 600. Botón destructivo: borde y texto `danger`, sin relleno.
- **Paneles**: fondo `sidebar`, separados del centro por un borde de 1 px.
- **Diálogos** (solo tema claro): `box-shadow: 0 8px 24px rgb(60 50 30 / 0.12)`.

## Movimiento

- Hover y cambios de estado: 150 ms `ease-out`.
- Zoom del mapa al entrar o subir de carpeta: 250 ms.
- Con `prefers-reduced-motion: reduce`, sin animaciones de zoom; solo cambios instantáneos.

## Implementación en Tailwind 4 + shadcn-vue

Va en `src/assets/main.css` (o el CSS que cree `shadcn-vue init`, sustituyendo sus valores). El tema se cambia con la clase `dark` en `<html>`.

```css
@import "tailwindcss";
@import "tw-animate-css";

@custom-variant dark (&:is(.dark *));

/* ---------- Tema claro (crema) ---------- */
:root {
  --radius: 0.625rem;

  --background: #F6F2EA;
  --foreground: #1F1D1A;
  --card: #FBF8F2;
  --card-foreground: #1F1D1A;
  --popover: #FBF8F2;
  --popover-foreground: #1F1D1A;
  --primary: #1F6A9E;
  --primary-foreground: #FBF8F2;
  --secondary: #F1ECE2;
  --secondary-foreground: #1F1D1A;
  --muted: #F1ECE2;
  --muted-foreground: #6E685E;
  --accent: #EAE4D8;              /* en shadcn "accent" = fondo de hover, no el acento de marca */
  --accent-foreground: #1F1D1A;
  --destructive: #B5443A;
  --border: #E2DBCD;
  --input: #D3CABA;
  --ring: #1F6A9E;
  --sidebar: #EFEAE0;
  --sidebar-foreground: #1F1D1A;
  --sidebar-border: #E2DBCD;

  /* Quadra */
  --titlebar: #ECE6DA;
  --surface-2: #F1ECE2;
  --border-strong: #D3CABA;
  --text-secondary: #4A4640;
  --tile-foreground: #1F1D1A;

  --safe: #23704F;   --safe-soft: #E1EEE4;
  --care: #8A560C;   --care-soft: #F4E7CF;
  --danger: #B5443A; --danger-soft: #F5E0DB;

  --cat-apps: #5E92E6;    --cat-games: #9C84F0;  --cat-system: #9AA1AC;
  --cat-video: #E8895A;   --cat-cache: #97B058;  --cat-dev: #3DB89C;
  --cat-archive: #D9AE3F; --cat-image: #E2729F;  --cat-audio: #3FB0BA;
  --cat-docs: #CBB88C;    --cat-other: #D3CCBF;
}

/* ---------- Tema oscuro ---------- */
.dark {
  --background: #0B0E13;
  --foreground: #E6EAF0;
  --card: #12161D;
  --card-foreground: #E6EAF0;
  --popover: #12161D;
  --popover-foreground: #E6EAF0;
  --primary: #7DD3FC;
  --primary-foreground: #0B0E13;
  --secondary: #171C25;
  --secondary-foreground: #E6EAF0;
  --muted: #171C25;
  --muted-foreground: #8C96A5;
  --accent: #1A2029;
  --accent-foreground: #F2F5F9;
  --destructive: #F28B82;
  --border: #1E2530;
  --input: #2A3240;
  --ring: #7DD3FC;
  --sidebar: #0D1116;
  --sidebar-foreground: #E6EAF0;
  --sidebar-border: #1E2530;

  --titlebar: #0E1218;
  --surface-2: #171C25;
  --border-strong: #2A3240;
  --text-secondary: #B7C0CC;
  --tile-foreground: #0B0E13;

  --safe: #7EE0B5;   --safe-soft: rgb(126 224 181 / 0.10);
  --care: #F2C46D;   --care-soft: rgb(242 196 109 / 0.10);
  --danger: #F28B82; --danger-soft: rgb(242 139 130 / 0.10);

  --cat-apps: #6FA8FF;    --cat-games: #B49CFF;  --cat-system: #8A93A3;
  --cat-video: #F29E6D;   --cat-cache: #A9C46C;  --cat-dev: #4FD1B5;
  --cat-archive: #E8C35A; --cat-image: #F27FAE;  --cat-audio: #5FD0D9;
  --cat-docs: #D9C9A3;    --cat-other: #B3BAC4;
}

/* ---------- Tokens para Tailwind ---------- */
@theme inline {
  --font-sans: "Inter", system-ui, sans-serif;
  --font-display: "Space Grotesk", "Inter", sans-serif;
  --font-mono: "JetBrains Mono", ui-monospace, monospace;

  --radius-sm: calc(var(--radius) - 4px);  /* 6px */
  --radius-md: calc(var(--radius) - 2px);  /* 8px */
  --radius-lg: var(--radius);              /* 10px */
  --radius-xl: calc(var(--radius) + 2px);  /* 12px */
  --radius-2xl: calc(var(--radius) + 6px); /* 16px */

  --color-background: var(--background);
  --color-foreground: var(--foreground);
  --color-card: var(--card);
  --color-card-foreground: var(--card-foreground);
  --color-popover: var(--popover);
  --color-popover-foreground: var(--popover-foreground);
  --color-primary: var(--primary);
  --color-primary-foreground: var(--primary-foreground);
  --color-secondary: var(--secondary);
  --color-secondary-foreground: var(--secondary-foreground);
  --color-muted: var(--muted);
  --color-muted-foreground: var(--muted-foreground);
  --color-accent: var(--accent);
  --color-accent-foreground: var(--accent-foreground);
  --color-destructive: var(--destructive);
  --color-border: var(--border);
  --color-input: var(--input);
  --color-ring: var(--ring);
  --color-sidebar: var(--sidebar);
  --color-sidebar-foreground: var(--sidebar-foreground);
  --color-sidebar-border: var(--sidebar-border);

  --color-titlebar: var(--titlebar);
  --color-surface-2: var(--surface-2);
  --color-border-strong: var(--border-strong);
  --color-text-secondary: var(--text-secondary);
  --color-tile-foreground: var(--tile-foreground);

  --color-safe: var(--safe);     --color-safe-soft: var(--safe-soft);
  --color-care: var(--care);     --color-care-soft: var(--care-soft);
  --color-danger: var(--danger); --color-danger-soft: var(--danger-soft);

  --color-cat-apps: var(--cat-apps);       --color-cat-games: var(--cat-games);
  --color-cat-system: var(--cat-system);   --color-cat-video: var(--cat-video);
  --color-cat-cache: var(--cat-cache);     --color-cat-dev: var(--cat-dev);
  --color-cat-archive: var(--cat-archive); --color-cat-image: var(--cat-image);
  --color-cat-audio: var(--cat-audio);     --color-cat-docs: var(--cat-docs);
  --color-cat-other: var(--cat-other);
}

@layer base {
  * { @apply border-border; }
  body {
    @apply bg-background text-foreground font-sans antialiased;
    font-size: 14px;
  }
  .num { font-family: var(--font-mono); font-variant-numeric: tabular-nums; }
}
```

Con esto quedan clases como `bg-sidebar`, `bg-titlebar`, `text-muted-foreground`, `text-safe`, `bg-care-soft`, `bg-cat-video`, `text-tile-foreground`, `font-display`, `font-mono` o `rounded-xl`.

## Cambio de tema

- Preferencia guardada con el plugin `store`: `"system" | "light" | "dark"`; por defecto `"system"`.
- En modo Sistema se escucha `matchMedia("(prefers-color-scheme: dark)")` y se pone o quita la clase `dark` en `<html>`.
- Para evitar un destello de color al abrir, la clase se aplica antes de montar Vue (un script pequeño en `index.html`) y la ventana de Tauri arranca con `backgroundColor` igual al `background` del tema.
- El treemap se dibuja en canvas: lee los colores con `getComputedStyle(document.documentElement)` y se redibuja cuando cambia el tema.
- La barra de título propia usa `titlebar`; los botones de ventana usan `accent` al pasar el ratón y `danger` en el de cerrar.
