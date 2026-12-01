export type CategoryKey =
  | "apps"
  | "games"
  | "system"
  | "video"
  | "cache"
  | "dev"
  | "archive"
  | "image"
  | "audio"
  | "docs"
  | "other";

export type SafetyLevel = "safe" | "care" | "danger";

export const CATEGORY_ORDER: readonly CategoryKey[] = [
  "apps",
  "games",
  "system",
  "video",
  "cache",
  "dev",
  "archive",
  "image",
  "audio",
  "docs",
  "other",
];

export function categoryKeyFromIndex(idx: number): CategoryKey {
  return CATEGORY_ORDER[idx] ?? "other";
}

export function safetyLevelFromIndex(idx: number): SafetyLevel {
  if (idx === 0) return "safe";
  if (idx === 2) return "danger";
  return "care";
}

export interface CategoryMeta {
  label: string;
  bgClass: string;
}

export const CATEGORY_META: Record<CategoryKey, CategoryMeta> = {
  apps: { label: "Aplicaciones", bgClass: "bg-cat-apps" },
  games: { label: "Juegos", bgClass: "bg-cat-games" },
  system: { label: "Sistema", bgClass: "bg-cat-system" },
  video: { label: "Vídeo", bgClass: "bg-cat-video" },
  cache: { label: "Caché y datos de apps", bgClass: "bg-cat-cache" },
  dev: { label: "Desarrollo", bgClass: "bg-cat-dev" },
  archive: { label: "Comprimidos y descargas", bgClass: "bg-cat-archive" },
  image: { label: "Imágenes", bgClass: "bg-cat-image" },
  audio: { label: "Audio", bgClass: "bg-cat-audio" },
  docs: { label: "Documentos", bgClass: "bg-cat-docs" },
  other: { label: "Otros", bgClass: "bg-cat-other" },
};

export interface SafetyMeta {
  shortLabel: string;
  ariaLabel: string;
  dotClass: string;
  textClass: string;
  softBgClass: string;
  solidBgClass: string;
}

export const SAFETY_META: Record<SafetyLevel, SafetyMeta> = {
  safe: {
    shortLabel: "Sí",
    ariaLabel: "Se puede borrar",
    dotClass: "bg-safe",
    textClass: "text-safe",
    softBgClass: "bg-safe-soft",
    solidBgClass: "bg-safe",
  },
  care: {
    shortLabel: "Con cuidado",
    ariaLabel: "Con cuidado",
    dotClass: "bg-care",
    textClass: "text-care",
    softBgClass: "bg-care-soft",
    solidBgClass: "bg-care",
  },
  danger: {
    shortLabel: "No",
    ariaLabel: "No borrar: sistema",
    dotClass: "bg-danger",
    textClass: "text-danger",
    softBgClass: "bg-danger-soft",
    solidBgClass: "bg-danger",
  },
};
