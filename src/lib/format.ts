const KIB = 1024;
const MIB = KIB * 1024;
const GIB = MIB * 1024;
const TIB = GIB * 1024;

/**
 * Formatea bytes en unidades binarias (base 1024), coincidiendo
 * con las cifras que muestra el Explorador de Windows.
 */
export function formatBytes(bytes: number): string {
  if (bytes <= 0) return "0 B";
  if (bytes >= TIB) {
    return `${(bytes / TIB).toFixed(2).replace(".", ",")} TB`;
  }
  if (bytes >= GIB) {
    const gb = bytes / GIB;
    const decimals = gb >= 100 ? 0 : 1;
    return `${gb.toFixed(decimals).replace(".", ",")} GB`;
  }
  if (bytes >= MIB) {
    return `${(bytes / MIB).toFixed(1).replace(".", ",")} MB`;
  }
  if (bytes >= KIB) {
    return `${Math.round(bytes / KIB)} KB`;
  }
  return `${Math.round(bytes)} B`;
}

export function bytesToGb(bytes: number): number {
  return bytes / GIB;
}

export function formatGb(gb: number): string {
  if (gb >= 1024) {
    return `${(gb / 1024).toFixed(2).replace(".", ",")} TB`;
  }
  return `${gb.toFixed(1).replace(".", ",")} GB`;
}

export function formatGbWhole(gb: number): string {
  if (gb >= 1024) {
    return `${(gb / 1024).toFixed(2).replace(".", ",")} TB`;
  }
  return `${Math.round(gb)} GB`;
}

export function formatPercent(value: number, total: number): string {
  if (total <= 0) return "0,0 %";
  return `${((value / total) * 100).toFixed(1).replace(".", ",")} %`;
}

export function formatCount(count: number): string {
  return count.toLocaleString("es-ES");
}

export function formatDuration(ms: number): string {
  if (ms < 1000) {
    return `${ms} ms`;
  }
  const secs = ms / 1000;
  if (secs < 60) {
    return `${secs.toFixed(1).replace(".", ",")} s`;
  }
  const mins = Math.floor(secs / 60);
  const rem = Math.round(secs % 60);
  return `${mins} min ${rem} s`;
}

export function formatEpochDate(epochSecs: number): string {
  if (!epochSecs || epochSecs <= 0) return "—";
  const nowMs = Date.now();
  const dateMs = epochSecs * 1000;
  const diffDays = Math.floor((nowMs - dateMs) / 86_400_000);

  if (diffDays <= 0) return "hoy";
  if (diffDays === 1) return "ayer";
  if (diffDays < 30) return `hace ${diffDays} días`;

  return new Intl.DateTimeFormat("es-ES", {
    day: "numeric",
    month: "short",
    year: "numeric",
  }).format(new Date(dateMs));
}
