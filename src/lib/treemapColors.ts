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
    categories: CAT_VARS.map((v) => read(v, "#B3BAC4")),
  };
}

/**
 * Clasificación visual ligera por nombre/extensión para colorear el mapa en Fase 5
 * (en la Fase 6 el motor Rust calculará `rect.category` con las reglas completas).
 */
export function resolveCategoryIndex(rect: TreemapRect): number {
  if (rect.isOther) return 10;
  if (rect.category > 0 && rect.category < CAT_VARS.length) {
    return rect.category;
  }

  const lower = rect.name.toLowerCase();

  if (rect.isDir) {
    if (lower.includes("windows") || lower === "system32" || lower === "winsxs") return 2;
    if (lower.includes("program files") || lower === "programdata") return 0;
    if (lower.includes("steam") || lower.includes("game") || lower.includes("epic")) return 1;
    if (lower.includes("video") || lower.includes("vídeo") || lower.includes("movie")) return 3;
    if (lower.includes("temp") || lower.includes("cache") || lower.includes("appdata")) return 4;
    if (
      lower === "node_modules" ||
      lower === ".git" ||
      lower.includes("dev") ||
      lower.includes("code") ||
      lower.includes("proyect") ||
      lower.includes("target")
    ) {
      return 5;
    }
    if (lower.includes("download") || lower.includes("descarga")) return 6;
    if (lower.includes("image") || lower.includes("imágen") || lower.includes("picture") || lower.includes("photo")) return 7;
    if (lower.includes("music") || lower.includes("audio")) return 8;
    if (lower.includes("doc")) return 9;

    // Color determinista agradable por nombre de carpeta
    let hash = 0;
    for (let i = 0; i < lower.length; i += 1) {
      hash = (hash * 31 + lower.charCodeAt(i)) | 0;
    }
    return Math.abs(hash) % 10;
  }

  const dot = lower.lastIndexOf(".");
  const ext = dot >= 0 ? lower.slice(dot + 1) : "";

  if (["mp4", "mkv", "avi", "mov", "wmv", "webm"].includes(ext)) return 3;
  if (["jpg", "jpeg", "png", "gif", "webp", "bmp", "svg", "psd", "raw"].includes(ext)) return 7;
  if (["mp3", "wav", "flac", "ogg", "m4a", "aac"].includes(ext)) return 8;
  if (["pdf", "doc", "docx", "xls", "xlsx", "ppt", "pptx", "txt", "md"].includes(ext)) return 9;
  if (["zip", "rar", "7z", "tar", "gz", "iso", "xz"].includes(ext)) return 6;
  if (["exe", "msi", "dll", "appx"].includes(ext)) return 0;
  if (["sys", "dmp", "cab", "cat"].includes(ext)) return 2;
  if (["ts", "js", "rs", "py", "json", "toml", "lock", "map"].includes(ext)) return 5;
  if (["tmp", "log", "bak", "cache"].includes(ext)) return 4;

  return 10;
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
