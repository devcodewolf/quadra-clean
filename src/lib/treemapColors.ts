import type { TreemapRect } from "@/lib/bindings";

export interface TreemapThemePalette {
  background: string;
  card: string;
  surface2: string;
  borderStrong: string;
  foreground: string;
  textSecondary: string;
  mutedForeground: string;
  tileForeground: string;
  safe: string;
  care: string;
  danger: string;
  categories: string[];
}

const CAT_VARS = [
  "--cat-apps",
  "--cat-games",
  "--cat-system",
  "--cat-video",
  "--cat-cache",
  "--cat-dev",
  "--cat-archive",
  "--cat-image",
  "--cat-audio",
  "--cat-docs",
  "--cat-other",
] as const;

export function readTreemapPalette(): TreemapThemePalette {
  const styles = getComputedStyle(document.documentElement);
  const read = (name: string, fallback: string): string =>
    styles.getPropertyValue(name).trim() || fallback;

  return {
    background: read("--background", "#0B0E13"),
    card: read("--card", "#151B24"),
    surface2: read("--surface-2", "#1C2330"),
    borderStrong: read("--border-strong", "#384459"),
    foreground: read("--foreground", "#E6EAF0"),
    textSecondary: read("--text-secondary", "#B7C0CC"),
    mutedForeground: read("--muted-foreground", "#8C96A5"),
    tileForeground: read("--tile-foreground", "#0B0E13"),
    safe: read("--safe", "#7EE0B5"),
    care: read("--care", "#F2C46D"),
    danger: read("--danger", "#F28B82"),
    categories: CAT_VARS.map((v) => read(v, "#B3BAC4")),
  };
}

export function resolveCategoryIndex(rect: TreemapRect): number {
  if (rect.isOther) return 10;
  if (rect.category >= 0 && rect.category < CAT_VARS.length) {
    return rect.category;
  }
  return 10;
}

export function safetyDotColor(safety: number, palette: TreemapThemePalette): string {
  if (safety === 0) return palette.safe;
  if (safety === 2) return palette.danger;
  return palette.care;
}

/**
 * Ajusta la luminosidad de un color hexadecimal en ±delta (-1..1),
 * según la guía DESIGN.md (±6 % para distinguir bloques hermanos).
 */
export function adjustHexBrightness(hex: string, delta: number): string {
  const clean = hex.replace("#", "");
  if (clean.length !== 6) return hex;
  const num = Number.parseInt(clean, 16);
  if (Number.isNaN(num)) return hex;

  const clamp = (v: number): number => Math.max(0, Math.min(255, Math.round(v)));
  const shift = delta * 255;
  const r = clamp(((num >> 16) & 0xff) + shift);
  const g = clamp(((num >> 8) & 0xff) + shift);
  const b = clamp((num & 0xff) + shift);

  return `rgb(${r}, ${g}, ${b})`;
}
