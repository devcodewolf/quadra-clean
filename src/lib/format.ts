export function formatGb(gb: number): string {
  if (gb >= 1000) {
    return `${(gb / 1000).toFixed(1).replace(".", ",")} TB`;
  }
  return `${gb.toFixed(1).replace(".", ",")} GB`;
}

export function formatGbWhole(gb: number): string {
  if (gb >= 1000) {
    const tb = gb / 1000;
    const formatted = Number.isInteger(tb) ? tb.toString() : tb.toFixed(1).replace(".", ",");
    return `${formatted} TB`;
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
