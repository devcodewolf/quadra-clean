import type { CategoryKey, SafetyLevel } from "@/lib/colors";

export interface MockDrive {
  id: string;
  letter: string;
  label: string;
  kind: string;
  fs: string;
  isSystem: boolean;
  usedGb: number;
  totalGb: number;
  scanned: boolean;
}

export interface MockItemPart {
  name: string;
  sizeLabel: string;
  widthPercent: number;
}

export interface MockScanItem {
  id: string;
  name: string;
  subtitle?: string;
  category: CategoryKey;
  categoryLabel: string;
  path: string;
  sizeGb: number;
  files: number;
  modified: string;
  safety: SafetyLevel;
  safetyLabel: string;
  hint: string;
  steamAppId?: string;
  parts: MockItemPart[];
}

export interface MockSuggestion {
  itemId: string;
  subtitle: string;
}

export interface MockTreeRow {
  id: string;
  itemId: string | null;
  depth: number;
  name: string;
  sizeGb: number;
  category: CategoryKey;
  safety: SafetyLevel;
  hasChildren: boolean;
  expanded: boolean;
  files: number;
  modified: string;
}

export interface MockCategoryShare {
  category: CategoryKey;
  label: string;
  sizeGb: number;
  percent: number;
}

export const MOCK_DRIVES: MockDrive[] = [
  {
    id: "C",
    letter: "C:",
    label: "Disco local (C:)",
    kind: "NVMe",
    fs: "NTFS",
    isSystem: true,
    usedGb: 476,
    totalGb: 931,
    scanned: true,
  },
  {
    id: "D",
    letter: "D:",
    label: "Datos (D:)",
    kind: "HDD",
    fs: "NTFS",
    isSystem: false,
    usedGb: 1200,
    totalGb: 2000,
    scanned: false,
  },
];

export const MOCK_ITEMS: Record<string, MockScanItem> = {
  nm: {
    id: "nm",
    name: "node_modules",
    subtitle: "12 carpetas",
    category: "dev",
    categoryLabel: "Desarrollo",
    path: "C:\\Users\\Raul\\Proyectos\\**\\node_modules (12 carpetas)",
    sizeGb: 21.4,
    files: 912408,
    modified: "hace 3 meses",
    safety: "safe",
    safetyLabel: "Seguro de borrar",
    hint: "Se vuelven a generar con npm install cuando retomes cada proyecto.",
    parts: [
      { name: "proyecto-web", sizeLabel: "6,8 GB", widthPercent: 32 },
      { name: "app-movil", sizeLabel: "4,1 GB", widthPercent: 19 },
      { name: "api-backend", sizeLabel: "3,2 GB", widthPercent: 15 },
      { name: "9 proyectos más", sizeLabel: "7,3 GB", widthPercent: 34 },
    ],
  },
  tmp: {
    id: "tmp",
    name: "Temporales y cachés",
    category: "cache",
    categoryLabel: "Caché y datos de apps",
    path: "C:\\Users\\Raul\\AppData\\Local\\Temp + cachés de apps",
    sizeGb: 9.6,
    files: 214330,
    modified: "ayer",
    safety: "safe",
    safetyLabel: "Seguro de borrar",
    hint: "Windows y las aplicaciones los vuelven a crear si los necesitan.",
    parts: [
      { name: "Temp de Windows", sizeLabel: "5,1 GB", widthPercent: 53 },
      { name: "Caché de navegadores", sizeLabel: "2,8 GB", widthPercent: 29 },
      { name: "Caché de npm y pnpm", sizeLabel: "1,7 GB", widthPercent: 18 },
    ],
  },
  old: {
    id: "old",
    name: "Descargas antiguas",
    subtitle: "1.022 archivos",
    category: "archive",
    categoryLabel: "Descargas",
    path: "C:\\Users\\Raul\\Downloads (sin modificar > 90 días)",
    sizeGb: 11.2,
    files: 1022,
    modified: "hace 3–14 meses",
    safety: "care",
    safetyLabel: "Revisa antes de borrar",
    hint: "Sobre todo instaladores y .zip que ya descomprimiste.",
    parts: [
      { name: "Instaladores (.exe, .msi)", sizeLabel: "7,4 GB", widthPercent: 66 },
      { name: "Comprimidos (.zip, .7z)", sizeLabel: "3,1 GB", widthPercent: 28 },
      { name: "Otros", sizeLabel: "0,7 GB", widthPercent: 6 },
    ],
  },
  bin: {
    id: "bin",
    name: "Papelera de reciclaje",
    category: "system",
    categoryLabel: "Sistema",
    path: "C:\\$Recycle.Bin",
    sizeGb: 3.1,
    files: 862,
    modified: "hace 6 días",
    safety: "safe",
    safetyLabel: "Vaciar es definitivo",
    hint: "Ya los borraste, pero siguen ocupando espacio hasta vaciarla.",
    parts: [
      { name: "Vídeos", sizeLabel: "1,9 GB", widthPercent: 61 },
      { name: "Otros", sizeLabel: "1,2 GB", widthPercent: 39 },
    ],
  },
  vid: {
    id: "vid",
    name: "Vídeos",
    category: "video",
    categoryLabel: "Vídeo",
    path: "C:\\Users\\Raul\\Videos",
    sizeGb: 48.2,
    files: 1204,
    modified: "hace 2 semanas",
    safety: "care",
    safetyLabel: "Revisa antes de borrar",
    hint: "Son archivos personales: ordena por tamaño y decide uno a uno.",
    parts: [
      { name: "Grabaciones de pantalla", sizeLabel: "22,4 GB", widthPercent: 46 },
      { name: "Exportaciones", sizeLabel: "15,1 GB", widthPercent: 31 },
      { name: "Otros", sizeLabel: "10,7 GB", widthPercent: 23 },
    ],
  },
  app: {
    id: "app",
    name: "AppData",
    category: "cache",
    categoryLabel: "Caché y datos de apps",
    path: "C:\\Users\\Raul\\AppData",
    sizeGb: 38.1,
    files: 402117,
    modified: "hoy",
    safety: "care",
    safetyLabel: "Limpia solo por partes",
    hint: "Mezcla configuración de apps con caché. Borra los temporales, no la carpeta entera.",
    parts: [
      { name: "Local\\Packages", sizeLabel: "16,2 GB", widthPercent: 43 },
      { name: "Roaming", sizeLabel: "12,3 GB", widthPercent: 32 },
      { name: "Temporales y cachés", sizeLabel: "9,6 GB", widthPercent: 25 },
    ],
  },
  dl: {
    id: "dl",
    name: "Descargas",
    category: "archive",
    categoryLabel: "Descargas",
    path: "C:\\Users\\Raul\\Downloads",
    sizeGb: 29.3,
    files: 3418,
    modified: "hace 4 días",
    safety: "care",
    safetyLabel: "Revisa antes de borrar",
    hint: "11,2 GB llevan más de 90 días sin modificarse.",
    parts: [
      { name: "Instaladores (.exe, .msi)", sizeLabel: "12,6 GB", widthPercent: 43 },
      { name: "Comprimidos (.zip, .7z)", sizeLabel: "9,8 GB", widthPercent: 33 },
      { name: "Otros", sizeLabel: "6,9 GB", widthPercent: 24 },
    ],
  },
  cp: {
    id: "cp",
    name: "Cyberpunk 2077",
    category: "games",
    categoryLabel: "Juegos",
    path: "C:\\SteamLibrary\\steamapps\\common\\Cyberpunk 2077",
    sizeGb: 71.0,
    files: 6891,
    modified: "jugado hace 5 meses",
    safety: "care",
    safetyLabel: "Con cuidado: es un juego instalado",
    hint: "Si borras la carpeta a mano, Steam sigue creyendo que el juego está instalado y da errores. Lo correcto es desinstalarlo desde Steam.",
    steamAppId: "1091500",
    parts: [
      { name: "archive\\pc\\content", sizeLabel: "58,2 GB", widthPercent: 82 },
      { name: "DLC", sizeLabel: "9,4 GB", widthPercent: 13 },
      { name: "Otros", sizeLabel: "3,4 GB", widthPercent: 5 },
    ],
  },
  win: {
    id: "win",
    name: "Windows",
    category: "system",
    categoryLabel: "Sistema",
    path: "C:\\Windows",
    sizeGb: 41.0,
    files: 198502,
    modified: "hace 2 días",
    safety: "danger",
    safetyLabel: "Sistema · protegido",
    hint: "QuadraClean no deja borrar archivos del sistema. Para esto usa el Liberador de espacio de Windows.",
    parts: [
      { name: "WinSxS", sizeLabel: "14,8 GB", widthPercent: 36 },
      { name: "System32", sizeLabel: "9,6 GB", widthPercent: 23 },
      { name: "Otros", sizeLabel: "16,6 GB", widthPercent: 41 },
    ],
  },
};

export const MOCK_SUGGESTIONS: MockSuggestion[] = [
  { itemId: "nm", subtitle: "En 12 proyectos · se regeneran" },
  { itemId: "tmp", subtitle: "Temp de Windows y cachés de apps" },
  { itemId: "old", subtitle: "Sin modificar en más de 90 días" },
  { itemId: "bin", subtitle: "Ya borrado, aún ocupa espacio" },
];

export const MOCK_CATEGORY_SHARES: MockCategoryShare[] = [
  { category: "apps", label: "Aplicaciones", sizeGb: 114, percent: 23.9 },
  { category: "games", label: "Juegos", sizeGb: 96, percent: 20.2 },
  { category: "system", label: "Sistema", sizeGb: 70, percent: 14.7 },
  { category: "video", label: "Vídeo", sizeGb: 48, percent: 10.1 },
  { category: "cache", label: "Caché y datos de apps", sizeGb: 38, percent: 8.0 },
  { category: "dev", label: "Desarrollo", sizeGb: 34, percent: 7.1 },
  { category: "archive", label: "Descargas", sizeGb: 29, percent: 6.1 },
  { category: "image", label: "Imágenes", sizeGb: 18, percent: 3.8 },
  { category: "other", label: "Documentos y otros", sizeGb: 29, percent: 6.1 },
];

export const MOCK_TREE_ROWS: MockTreeRow[] = [
  { id: "r-users", itemId: null, depth: 0, name: "Users", sizeGb: 182, category: "system", safety: "care", hasChildren: true, expanded: true, files: 1104233, modified: "hoy" },
  { id: "r-raul", itemId: null, depth: 1, name: "Raul", sizeGb: 182, category: "system", safety: "care", hasChildren: true, expanded: true, files: 1101870, modified: "hoy" },
  { id: "r-vid", itemId: "vid", depth: 2, name: "Vídeos", sizeGb: 48.2, category: "video", safety: "care", hasChildren: true, expanded: false, files: 1204, modified: "hace 2 sem." },
  { id: "r-app", itemId: "app", depth: 2, name: "AppData", sizeGb: 38.1, category: "cache", safety: "care", hasChildren: true, expanded: true, files: 402117, modified: "hoy" },
  { id: "r-pkg", itemId: null, depth: 3, name: "Local\\Packages", sizeGb: 16.2, category: "cache", safety: "care", hasChildren: true, expanded: false, files: 121540, modified: "hoy" },
  { id: "r-roam", itemId: null, depth: 3, name: "Roaming", sizeGb: 12.3, category: "cache", safety: "care", hasChildren: true, expanded: false, files: 66247, modified: "ayer" },
  { id: "r-tmp", itemId: "tmp", depth: 3, name: "Temporales y cachés", sizeGb: 9.6, category: "cache", safety: "safe", hasChildren: true, expanded: false, files: 214330, modified: "ayer" },
  { id: "r-proj", itemId: null, depth: 2, name: "Proyectos", sizeGb: 34.0, category: "dev", safety: "care", hasChildren: true, expanded: true, files: 958116, modified: "hace 3 días" },
  { id: "r-nm", itemId: "nm", depth: 3, name: "node_modules (12)", sizeGb: 21.4, category: "dev", safety: "safe", hasChildren: true, expanded: false, files: 912408, modified: "hace 3 meses" },
  { id: "r-git", itemId: null, depth: 3, name: "Código y .git", sizeGb: 12.6, category: "dev", safety: "care", hasChildren: true, expanded: false, files: 45708, modified: "hace 3 días" },
  { id: "r-dl", itemId: "dl", depth: 2, name: "Descargas", sizeGb: 29.3, category: "archive", safety: "care", hasChildren: true, expanded: false, files: 3418, modified: "hace 4 días" },
  { id: "r-img", itemId: null, depth: 2, name: "Imágenes", sizeGb: 18.0, category: "image", safety: "care", hasChildren: true, expanded: false, files: 24910, modified: "hace 1 sem." },
  { id: "r-doc", itemId: null, depth: 2, name: "Documentos", sizeGb: 9.0, category: "docs", safety: "care", hasChildren: true, expanded: false, files: 8112, modified: "ayer" },
  { id: "r-steam", itemId: null, depth: 0, name: "SteamLibrary", sizeGb: 96.0, category: "games", safety: "care", hasChildren: true, expanded: true, files: 21407, modified: "hace 5 meses" },
  { id: "r-cp", itemId: "cp", depth: 1, name: "Cyberpunk 2077", sizeGb: 71.0, category: "games", safety: "care", hasChildren: true, expanded: false, files: 6891, modified: "hace 5 meses" },
  { id: "r-other-g", itemId: null, depth: 1, name: "Otros juegos", sizeGb: 13.0, category: "games", safety: "care", hasChildren: true, expanded: false, files: 9950, modified: "hace 2 meses" },
  { id: "r-hades", itemId: null, depth: 1, name: "Hades II", sizeGb: 12.0, category: "games", safety: "care", hasChildren: true, expanded: false, files: 4566, modified: "hace 3 sem." },
  { id: "r-pf", itemId: null, depth: 0, name: "Program Files", sizeGb: 68.0, category: "apps", safety: "danger", hasChildren: true, expanded: false, files: 142880, modified: "hace 2 días" },
  { id: "r-win", itemId: "win", depth: 0, name: "Windows", sizeGb: 41.0, category: "system", safety: "danger", hasChildren: true, expanded: false, files: 198502, modified: "hace 2 días" },
  { id: "r-pf86", itemId: null, depth: 0, name: "Program Files (x86)", sizeGb: 24.0, category: "apps", safety: "danger", hasChildren: true, expanded: false, files: 61023, modified: "hace 1 mes" },
  { id: "r-pd", itemId: null, depth: 0, name: "ProgramData", sizeGb: 22.0, category: "apps", safety: "danger", hasChildren: true, expanded: false, files: 38770, modified: "hoy" },
  { id: "r-page", itemId: null, depth: 0, name: "pagefile.sys", sizeGb: 16.0, category: "system", safety: "danger", hasChildren: false, expanded: false, files: 1, modified: "hoy" },
  { id: "r-hiber", itemId: null, depth: 0, name: "hiberfil.sys", sizeGb: 12.8, category: "system", safety: "danger", hasChildren: false, expanded: false, files: 1, modified: "hoy" },
];

export const MOCK_SCAN_STATS = {
  durationLabel: "3,8 s",
  files: 1284392,
  folders: 96104,
  inaccessibleFolders: 14,
  ramLabel: "41 MB",
};
