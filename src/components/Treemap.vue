<script setup lang="ts">
import { computed, onMounted, onUnmounted, ref, watch } from "vue";
import { Lock } from "@lucide/vue";
import SafetyBadge from "@/components/SafetyBadge.vue";
import { commands, type TreemapRect } from "@/lib/bindings";
import { useScanStore } from "@/stores/scan";
import { useUiStore } from "@/stores/ui";
import { formatBytes, formatCount, formatPercent } from "@/lib/format";
import {
  adjustHexBrightness,
  readTreemapPalette,
  resolveCategoryIndex,
  safetyDotColor,
  type TreemapThemePalette,
} from "@/lib/treemapColors";
import { SAFETY_META, safetyLevelFromIndex } from "@/lib/colors";

const emit = defineEmits<{
  contextmenuNode: [payload: { nodeId: number; x: number; y: number }];
}>();

const scanStore = useScanStore();
const uiStore = useUiStore();

const containerRef = ref<HTMLElement | null>(null);
const canvasRef = ref<HTMLCanvasElement | null>(null);

const rects = ref<TreemapRect[]>([]);
const hoveredRect = ref<TreemapRect | null>(null);
const mousePos = ref<{ x: number; y: number }>({ x: 0, y: 0 });
const canvasSize = ref<{ w: number; h: number }>({ w: 0, h: 0 });
const isZooming = ref<boolean>(false);

let resizeObserver: ResizeObserver | null = null;
let fetchSeq = 0;
let resizeRaf: number | null = null;

const totalRootBytes = computed(() => {
  let sum = 0;
  for (const r of rects.value) {
    if (r.depth === 1) sum += r.size;
  }
  return sum > 0 ? sum : (scanStore.scanStats?.totalBytes ?? 0);
});

const tooltipStyle = computed(() => {
  const pad = 14;
  const tipW = 240;
  const tipH = 96;
  let left = mousePos.value.x + pad;
  let top = mousePos.value.y + pad;

  if (left + tipW > canvasSize.value.w) {
    left = Math.max(8, mousePos.value.x - tipW - pad);
  }
  if (top + tipH > canvasSize.value.h) {
    top = Math.max(8, mousePos.value.y - tipH - pad);
  }
  return { left: `${left}px`, top: `${top}px` };
});

function tileRing(id: string): string {
  if (scanStore.selectedItemId !== id) return "";
  return "ring-[3px] ring-inset ring-foreground outline outline-2 -outline-offset-[5px] outline-background brightness-105";
}

async function fetchLayout(): Promise<void> {
  if (!scanStore.hasRealIndex) {
    rects.value = [];
    return;
  }
  const { w, h } = canvasSize.value;
  if (w < 20 || h < 20) return;

  const mySeq = ++fetchSeq;
  try {
    const result = await commands.getTreemap(scanStore.currentNodeId, w, h, 2, 26);
    if (mySeq !== fetchSeq) return;
    rects.value = result;
    hoveredRect.value = null;
    drawCanvas();
  } catch {
    if (mySeq === fetchSeq) {
      rects.value = [];
      drawCanvas();
    }
  }
}

function truncateText(ctx: CanvasRenderingContext2D, text: string, maxWidth: number): string {
  if (maxWidth <= 8) return "";
  if (ctx.measureText(text).width <= maxWidth) return text;
  const ellipsis = "…";
  const ellipsisW = ctx.measureText(ellipsis).width;
  if (ellipsisW >= maxWidth) return "";

  let lo = 0;
  let hi = text.length;
  while (lo < hi) {
    const mid = (lo + hi + 1) >> 1;
    if (ctx.measureText(text.slice(0, mid)).width + ellipsisW <= maxWidth) {
      lo = mid;
    } else {
      hi = mid - 1;
    }
  }
  return lo > 0 ? text.slice(0, lo) + ellipsis : "";
}

function drawSafetyDot(
  ctx: CanvasRenderingContext2D,
  cx: number,
  cy: number,
  safety: number,
  palette: TreemapThemePalette,
): void {
  // Anillo exterior de 2 px del color de fondo para contraste sobre cualquier bloque
  ctx.beginPath();
  ctx.arc(cx, cy, 5.5, 0, Math.PI * 2);
  ctx.fillStyle = palette.background;
  ctx.fill();

  // Punto de seguridad de 8 px (radio 3.8 px)
  ctx.beginPath();
  ctx.arc(cx, cy, 3.8, 0, Math.PI * 2);
  ctx.fillStyle = safetyDotColor(safety, palette);
  ctx.fill();
}

function drawCanvas(): void {
  const canvas = canvasRef.value;
  if (!canvas) return;
  const ctx = canvas.getContext("2d");
  if (!ctx) return;

  const { w, h } = canvasSize.value;
  if (w <= 0 || h <= 0) return;

  const dpr = window.devicePixelRatio || 1;
  const targetW = Math.round(w * dpr);
  const targetH = Math.round(h * dpr);
  if (canvas.width !== targetW || canvas.height !== targetH) {
    canvas.width = targetW;
    canvas.height = targetH;
  }

  ctx.setTransform(dpr, 0, 0, dpr, 0, 0);

  const palette: TreemapThemePalette = readTreemapPalette();
  ctx.fillStyle = palette.background;
  ctx.fillRect(0, 0, w, h);

  const isDark = uiStore.resolvedTheme === "dark";
  const selectedId = scanStore.selectedNodeId;
  const hoveredId = hoveredRect.value && !hoveredRect.value.isOther ? hoveredRect.value.id : null;
  const hoveredOther = hoveredRect.value?.isOther ? hoveredRect.value : null;

  for (let i = 0; i < rects.value.length; i += 1) {
    const r = rects.value[i];
    const inset = r.isContainer ? 2 : 1.5;
    const rx = r.x + inset;
    const ry = r.y + inset;
    const rw = r.w - inset * 2;
    const rh = r.h - inset * 2;
    if (rw <= 2 || rh <= 2) continue;

    const isSelected = !r.isOther && selectedId !== null && r.id === selectedId;
    const isHovered = r.isOther
      ? hoveredOther === r
      : hoveredId !== null && r.id === hoveredId;

    if (r.isContainer) {
      ctx.beginPath();
      ctx.roundRect(rx, ry, rw, rh, 8);
      ctx.fillStyle = palette.card;
      ctx.fill();

      ctx.strokeStyle = isSelected ? palette.foreground : palette.borderStrong;
      ctx.lineWidth = isSelected ? 2 : 1;
      ctx.stroke();

      // Cabecera de carpeta contenedora con punto de seguridad
      if (rw >= 64) {
        ctx.save();
        ctx.beginPath();
        ctx.rect(rx + 4, ry + 2, rw - 8, 18);
        ctx.clip();

        drawSafetyDot(ctx, rx + 11, ry + 11, r.safety, palette);

        const sizeText = formatBytes(r.size);
        ctx.font = '500 11px "JetBrains Mono", monospace';
        const sizeW = ctx.measureText(sizeText).width;
        const showSize = rw >= sizeW + 72;

        ctx.font = '600 11px "Inter", system-ui, sans-serif';
        ctx.fillStyle = isHovered || isSelected ? palette.foreground : palette.textSecondary;
        ctx.textBaseline = "middle";
        const nameMaxW = showSize ? rw - sizeW - 34 : rw - 26;
        const label = truncateText(ctx, r.name, nameMaxW);
        ctx.fillText(label, rx + 21, ry + 11);

        if (showSize) {
          ctx.font = '400 11px "JetBrains Mono", monospace';
          ctx.fillStyle = palette.mutedForeground;
          ctx.textAlign = "right";
          ctx.fillText(sizeText, rx + rw - 7, ry + 11);
          ctx.textAlign = "left";
        }
        ctx.restore();
      }
      continue;
    }

    // Bloque hoja (archivo, carpeta compacta o "Otros")
    const catIdx = resolveCategoryIndex(r);
    const baseHex = palette.categories[catIdx] ?? palette.categories[10];
    const shadeDelta = ((i % 3) - 1) * 0.045;
    const fill = r.isOther ? palette.categories[10] : adjustHexBrightness(baseHex, shadeDelta);

    ctx.beginPath();
    ctx.roundRect(rx, ry, rw, rh, 6);
    ctx.fillStyle = fill;
    ctx.fill();

    if (isHovered) {
      ctx.fillStyle = isDark ? "rgba(255, 255, 255, 0.14)" : "rgba(0, 0, 0, 0.07)";
      ctx.fill();
    }

    if (isSelected) {
      ctx.save();
      ctx.beginPath();
      ctx.roundRect(rx + 1.5, ry + 1.5, rw - 3, rh - 3, 5);
      ctx.strokeStyle = palette.foreground;
      ctx.lineWidth = 3;
      ctx.stroke();

      ctx.beginPath();
      ctx.roundRect(rx + 4, ry + 4, Math.max(0, rw - 8), Math.max(0, rh - 8), 3);
      ctx.strokeStyle = palette.background;
      ctx.lineWidth = 1.5;
      ctx.stroke();
      ctx.restore();
    }

    // Etiquetas internas + punto de seguridad cuando el bloque es suficientemente grande
    if (rw >= 46 && rh >= 24) {
      ctx.save();
      ctx.beginPath();
      ctx.roundRect(rx + 3, ry + 3, rw - 6, rh - 6, 3);
      ctx.clip();

      const padX = rw >= 90 ? 8 : 5;
      const padY = rh >= 48 ? 10 : 7;
      const fontSize = rw >= 130 && rh >= 60 ? 13 : 11.5;

      const showDot = !r.isOther && rw >= 60;
      const textOffsetX = showDot ? 15 : 0;

      if (showDot) {
        drawSafetyDot(ctx, rx + padX + 5, ry + padY + fontSize * 0.52, r.safety, palette);
      }

      ctx.font = `600 ${fontSize}px "Inter", system-ui, sans-serif`;
      ctx.fillStyle = palette.tileForeground;
      ctx.textBaseline = "top";
      const title = truncateText(ctx, r.name, rw - padX * 2 - textOffsetX);
      ctx.fillText(title, rx + padX + textOffsetX, ry + padY);

      if (rh >= 42 && rw >= 58) {
        ctx.font = '500 11px "JetBrains Mono", monospace';
        ctx.globalAlpha = 0.85;
        const sizeStr = truncateText(ctx, formatBytes(r.size), rw - padX * 2);
        ctx.fillText(sizeStr, rx + padX, ry + padY + fontSize + 4);
        ctx.globalAlpha = 1;
      }

      ctx.restore();
    }
  }
}

function hitTest(x: number, y: number): TreemapRect | null {
  // Recorrer en orden inverso para acertar primero los hijos internos sobre sus contenedores.
  for (let i = rects.value.length - 1; i >= 0; i -= 1) {
    const r = rects.value[i];
    if (x >= r.x && x <= r.x + r.w && y >= r.y && y <= r.y + r.h) {
      return r;
    }
  }
  return null;
}

function getLocalCoords(event: MouseEvent): { x: number; y: number } {
  const canvas = canvasRef.value;
  if (!canvas) return { x: 0, y: 0 };
  const bounds = canvas.getBoundingClientRect();
  return {
    x: event.clientX - bounds.left,
    y: event.clientY - bounds.top,
  };
}

function handlePointerMove(event: MouseEvent): void {
  const pos = getLocalCoords(event);
  mousePos.value = pos;
  const hit = hitTest(pos.x, pos.y);
  if (hit !== hoveredRect.value) {
    hoveredRect.value = hit;
    drawCanvas();
  }
}

function handlePointerLeave(): void {
  if (hoveredRect.value !== null) {
    hoveredRect.value = null;
    drawCanvas();
  }
}

function handleClick(event: MouseEvent): void {
  const pos = getLocalCoords(event);
  const hit = hitTest(pos.x, pos.y);
  if (!hit || hit.isOther) return;

  scanStore.selectRealNode({
    id: hit.id,
    parentId: hit.parentId,
    name: hit.name,
    isDir: hit.isDir,
    hasChildren: hit.isDir && hit.files > 0,
    size: hit.size,
    files: hit.files,
    modified: hit.modified,
    category: hit.category,
    safety: hit.safety,
  });
  drawCanvas();
}

function triggerZoomAnimation(): void {
  const reduced = window.matchMedia("(prefers-reduced-motion: reduce)").matches;
  if (reduced) return;
  isZooming.value = true;
  window.setTimeout(() => {
    isZooming.value = false;
  }, 200);
}

function handleDoubleClick(event: MouseEvent): void {
  const pos = getLocalCoords(event);
  const hit = hitTest(pos.x, pos.y);
  if (!hit || hit.isOther || !hit.isDir) return;
  triggerZoomAnimation();
  void scanStore.enterNode(hit.id);
}

function handleContextMenu(event: MouseEvent): void {
  const pos = getLocalCoords(event);
  const hit = hitTest(pos.x, pos.y);
  if (!hit || hit.isOther) return;

  scanStore.selectRealNode({
    id: hit.id,
    parentId: hit.parentId,
    name: hit.name,
    isDir: hit.isDir,
    hasChildren: hit.isDir && hit.files > 0,
    size: hit.size,
    files: hit.files,
    modified: hit.modified,
    category: hit.category,
    safety: hit.safety,
  });
  drawCanvas();
  emit("contextmenuNode", {
    nodeId: hit.id,
    x: event.clientX,
    y: event.clientY,
  });
}

function attachObserver(): void {
  const el = containerRef.value;
  if (!el) return;
  resizeObserver?.disconnect();
  resizeObserver = new ResizeObserver((entries) => {
    const entry = entries[0];
    if (!entry) return;
    const nextW = Math.floor(entry.contentRect.width);
    const nextH = Math.floor(entry.contentRect.height);
    if (nextW === canvasSize.value.w && nextH === canvasSize.value.h) return;
    canvasSize.value = { w: nextW, h: nextH };
    if (resizeRaf !== null) cancelAnimationFrame(resizeRaf);
    resizeRaf = requestAnimationFrame(() => {
      void fetchLayout();
    });
  });
  resizeObserver.observe(el);
}

onMounted(() => {
  attachObserver();
});

onUnmounted(() => {
  resizeObserver?.disconnect();
  if (resizeRaf !== null) cancelAnimationFrame(resizeRaf);
});

watch(
  () => [
    scanStore.hasRealIndex,
    scanStore.indexRevision,
    scanStore.currentNodeId,
    scanStore.scanStats?.rootPath,
    scanStore.scanStats?.durationMs,
  ],
  () => {
    void fetchLayout();
  },
);

watch(
  () => [scanStore.selectedNodeId, uiStore.resolvedTheme],
  () => {
    drawCanvas();
  },
);

watch(containerRef, () => {
  attachObserver();
});
</script>

<template>
  <!-- Mapa real en Canvas 2D -->
  <div
    v-if="scanStore.hasRealIndex"
    ref="containerRef"
    class="relative w-full h-full flex-1 min-h-[320px] rounded-xl bg-background border border-border-strong overflow-hidden select-none"
  >
    <canvas
      ref="canvasRef"
      class="block w-full h-full transition-transform duration-200 ease-out"
      :class="[
        hoveredRect && !hoveredRect.isOther ? 'cursor-pointer' : 'cursor-default',
        isZooming ? 'scale-[1.015] opacity-90' : 'scale-100 opacity-100',
      ]"
      @mousemove="handlePointerMove"
      @mouseleave="handlePointerLeave"
      @click="handleClick"
      @dblclick="handleDoubleClick"
      @contextmenu.prevent="handleContextMenu"
    />

    <!-- Tooltip flotante -->
    <div
      v-if="hoveredRect"
      class="pointer-events-none absolute z-20 w-[240px] rounded-lg border border-border-strong bg-popover/95 px-3 py-2 text-xs shadow-md backdrop-blur-xs"
      :style="tooltipStyle"
    >
      <div class="flex items-center gap-1.5 min-w-0">
        <SafetyBadge
          v-if="!hoveredRect.isOther"
          variant="dot"
          :level="safetyLevelFromIndex(hoveredRect.safety)"
        />
        <span class="font-semibold text-foreground truncate">
          {{ hoveredRect.name }}
        </span>
      </div>
      <div class="mt-1 flex items-center justify-between num text-text-secondary">
        <span>{{ formatBytes(hoveredRect.size) }}</span>
        <span class="text-muted-foreground">
          {{ formatPercent(hoveredRect.size, totalRootBytes) }}
        </span>
      </div>
      <div class="mt-1 flex items-center justify-between text-[11px] text-muted-foreground">
        <span :class="!hoveredRect.isOther ? SAFETY_META[safetyLevelFromIndex(hoveredRect.safety)].textClass : ''">
          {{
            hoveredRect.isOther
              ? "Elementos pequeños agrupados"
              : SAFETY_META[safetyLevelFromIndex(hoveredRect.safety)].ariaLabel
          }}
        </span>
        <span v-if="hoveredRect.isDir && !hoveredRect.isOther" class="text-primary">
          Doble clic
        </span>
        <span v-else-if="!hoveredRect.isOther" class="num">
          {{ formatCount(hoveredRect.files) }} arch.
        </span>
      </div>
    </div>
  </div>

  <!-- Vista previa de ejemplo antes del primer escaneo -->
  <div
    v-else
    class="relative w-full h-[540px] rounded-xl bg-background border border-muted-foreground/45 overflow-hidden select-none"
  >
    <!-- Users\Raul -->
    <div class="absolute p-[3px] left-0 top-0 w-[38.2%] h-full">
      <div class="h-full bg-card border border-muted-foreground/45 rounded-[9px] p-1 flex flex-col gap-1">
        <div class="flex justify-between gap-2 px-1.5 py-0.5 text-[11px] text-text-secondary whitespace-nowrap">
          <span class="truncate">Users\Raul</span>
          <span class="num shrink-0">182 GB</span>
        </div>

        <div class="flex-1 min-h-0 flex flex-col gap-[3px]">
          <div class="flex-[86] min-h-0 flex gap-[3px]">
            <button
              type="button"
              class="flex-[48] min-w-0 text-left rounded-sm p-2.5 flex flex-col gap-0.5 overflow-hidden bg-cat-video text-tile-foreground hover:brightness-108 transition duration-150 cursor-pointer"
              :class="tileRing('vid')"
              @click="scanStore.selectItem('vid')"
            >
              <span class="text-sm font-semibold flex items-center gap-1 min-w-0 w-full">
                <SafetyBadge variant="dot" level="care" />
                <span class="truncate">Vídeos</span>
              </span>
              <span class="num text-xs">48,2 GB</span>
            </button>

            <div
              class="flex-[38] min-w-0 rounded-sm p-[3px] flex flex-col gap-[3px] bg-surface-2 border border-muted-foreground/45"
              :class="tileRing('app')"
            >
              <button
                type="button"
                class="text-left text-[11px] px-1.5 py-0.5 flex justify-between items-center gap-1.5 text-text-secondary whitespace-nowrap hover:text-foreground cursor-pointer"
                @click="scanStore.selectItem('app')"
              >
                <span class="flex items-center gap-1 min-w-0">
                  <SafetyBadge variant="dot" level="care" />
                  <span class="truncate">AppData</span>
                </span>
                <span class="num shrink-0">38,1 GB</span>
              </button>

              <div class="flex-[16.2] min-h-0 rounded-[5px] p-2 overflow-hidden bg-cat-cache/90 text-tile-foreground flex flex-col gap-0.5">
                <span class="text-xs font-semibold flex items-center gap-1 min-w-0">
                  <SafetyBadge variant="dot" level="care" />
                  <span class="truncate">Local\Packages</span>
                </span>
                <span class="num text-[11px]">16,2 GB</span>
              </div>

              <div class="flex-[12.3] min-h-0 rounded-[5px] p-2 overflow-hidden bg-cat-cache/80 text-tile-foreground flex flex-col gap-0.5">
                <span class="text-xs font-semibold flex items-center gap-1 min-w-0">
                  <SafetyBadge variant="dot" level="care" />
                  <span class="truncate">Roaming</span>
                </span>
                <span class="num text-[11px]">12,3 GB</span>
              </div>

              <button
                type="button"
                class="flex-[9.6] min-h-0 text-left rounded-[5px] p-2 overflow-hidden bg-cat-cache text-tile-foreground flex items-start justify-between gap-1.5 hover:brightness-108 transition duration-150 cursor-pointer"
                :class="tileRing('tmp')"
                @click="scanStore.selectItem('tmp')"
              >
                <span class="flex flex-col gap-0.5 min-w-0">
                  <span class="text-xs font-semibold flex items-center gap-1 min-w-0">
                    <SafetyBadge variant="dot" level="safe" />
                    <span class="truncate">Temporales</span>
                  </span>
                  <span class="num text-[11px]">9,6 GB</span>
                </span>
                <span class="text-[10px] font-semibold px-1.5 py-0.5 rounded-full bg-background text-safe shrink-0">
                  Limpiable
                </span>
              </button>
            </div>
          </div>

          <div class="flex-[63] min-h-0 flex gap-[3px]">
            <div class="flex-[34] min-w-0 rounded-sm p-[3px] flex flex-col gap-[3px] bg-surface-2 border border-muted-foreground/45">
              <div class="text-[11px] px-1.5 py-0.5 flex justify-between items-center gap-1.5 text-text-secondary whitespace-nowrap">
                <span class="flex items-center gap-1 min-w-0">
                  <SafetyBadge variant="dot" level="care" />
                  <span class="truncate">Proyectos</span>
                </span>
                <span class="num shrink-0">34,0 GB</span>
              </div>

              <div class="flex-1 min-h-0 flex gap-[3px]">
                <button
                  type="button"
                  class="flex-[21.4] min-w-0 text-left rounded-[5px] p-2 overflow-hidden bg-cat-dev text-tile-foreground flex flex-col gap-1 hover:brightness-108 transition duration-150 cursor-pointer"
                  :class="tileRing('nm')"
                  @click="scanStore.selectItem('nm')"
                >
                  <span class="text-xs font-semibold flex items-center gap-1 min-w-0 w-full">
                    <SafetyBadge variant="dot" level="safe" />
                    <span class="truncate">node_modules</span>
                  </span>
                  <span class="num text-[11px]">21,4 GB</span>
                  <span class="self-start text-[10px] font-semibold px-1.5 py-0.5 rounded-full bg-background text-safe">
                    Limpiable
                  </span>
                </button>

                <div class="flex-[12.6] min-w-0 rounded-[5px] p-2 overflow-hidden bg-cat-dev/80 text-tile-foreground flex flex-col gap-0.5">
                  <span class="text-xs font-semibold flex items-center gap-1 min-w-0">
                    <SafetyBadge variant="dot" level="care" />
                    <span class="truncate">Código y .git</span>
                  </span>
                  <span class="num text-[11px]">12,6 GB</span>
                </div>
              </div>
            </div>

            <button
              type="button"
              class="flex-[29.3] min-w-0 text-left rounded-sm p-2.5 overflow-hidden bg-cat-archive text-tile-foreground flex flex-col gap-0.5 hover:brightness-108 transition duration-150 cursor-pointer"
              :class="tileRing('dl')"
              @click="scanStore.selectItem('dl')"
            >
              <span class="text-[13px] font-semibold flex items-center gap-1 min-w-0 w-full">
                <SafetyBadge variant="dot" level="care" />
                <span class="truncate">Descargas</span>
              </span>
              <span class="num text-xs">29,3 GB</span>
            </button>
          </div>

          <div class="flex-[33] min-h-0 flex gap-[3px]">
            <div class="flex-[18] min-w-0 rounded-sm p-2 overflow-hidden bg-cat-image text-tile-foreground flex flex-col gap-0.5">
              <span class="text-xs font-semibold flex items-center gap-1 min-w-0">
                <SafetyBadge variant="dot" level="care" />
                <span class="truncate">Imágenes</span>
              </span>
              <span class="num text-[11px]">18,0 GB</span>
            </div>

            <div class="flex-[9] min-w-0 rounded-sm p-2 overflow-hidden bg-cat-docs text-tile-foreground flex flex-col gap-0.5">
              <span class="text-xs font-semibold flex items-center gap-1 min-w-0">
                <SafetyBadge variant="dot" level="care" />
                <span class="truncate">Documentos</span>
              </span>
              <span class="num text-[11px]">9,0 GB</span>
            </div>

            <div class="flex-[6] min-w-0 rounded-sm p-2 overflow-hidden bg-cat-other text-tile-foreground flex flex-col gap-0.5">
              <span class="text-xs font-semibold flex items-center gap-1 min-w-0">
                <SafetyBadge variant="dot" level="care" />
                <span class="truncate">Otros</span>
              </span>
              <span class="num text-[11px]">6 GB</span>
            </div>
          </div>
        </div>
      </div>
    </div>

    <!-- SteamLibrary -->
    <div class="absolute p-[3px] left-[38.2%] top-0 w-[36.2%] h-[55.8%]">
      <div class="h-full bg-card border border-muted-foreground/45 rounded-[9px] p-1 flex flex-col gap-1">
        <div class="flex justify-between items-center gap-2 px-1.5 py-0.5 text-[11px] text-text-secondary whitespace-nowrap">
          <span class="flex items-center gap-1 min-w-0">
            <SafetyBadge variant="dot" level="care" />
            <span class="truncate">SteamLibrary</span>
          </span>
          <span class="num shrink-0">96 GB</span>
        </div>

        <div class="flex-1 min-h-0 flex gap-[3px]">
          <button
            type="button"
            class="flex-[71] min-w-0 text-left rounded-sm p-2.5 overflow-hidden bg-cat-games text-tile-foreground flex flex-col gap-0.5 hover:brightness-108 transition duration-150 cursor-pointer"
            :class="tileRing('cp')"
            @click="scanStore.selectItem('cp')"
          >
            <span class="text-sm font-semibold flex items-center gap-1 min-w-0 w-full">
              <SafetyBadge variant="dot" level="care" />
              <span class="truncate">Cyberpunk 2077</span>
            </span>
            <span class="num text-xs">71,0 GB</span>
            <span class="text-[11px] mt-1 opacity-80">Sin jugar hace 5 meses</span>
          </button>

          <div class="flex-[25] min-w-0 flex flex-col gap-[3px]">
            <div class="flex-[13] min-h-0 rounded-sm p-2 overflow-hidden bg-cat-games/85 text-tile-foreground flex flex-col gap-0.5">
              <span class="text-xs font-semibold flex items-center gap-1 min-w-0">
                <SafetyBadge variant="dot" level="care" />
                <span class="truncate">Otros juegos</span>
              </span>
              <span class="num text-[11px]">13,0 GB</span>
            </div>
            <div class="flex-[12] min-h-0 rounded-sm p-2 overflow-hidden bg-cat-games/70 text-tile-foreground flex flex-col gap-0.5">
              <span class="text-xs font-semibold flex items-center gap-1 min-w-0">
                <SafetyBadge variant="dot" level="care" />
                <span class="truncate">Hades II</span>
              </span>
              <span class="num text-[11px]">12,0 GB</span>
            </div>
          </div>
        </div>
      </div>
    </div>

    <!-- Program Files -->
    <div class="absolute p-[3px] left-[74.4%] top-0 w-[25.6%] h-[55.8%]">
      <div class="h-full bg-card border border-muted-foreground/45 rounded-[9px] p-1 flex flex-col gap-1">
        <div class="flex justify-between items-center gap-2 px-1.5 py-0.5 text-[11px] text-text-secondary whitespace-nowrap">
          <span class="flex items-center gap-1 min-w-0">
            <SafetyBadge variant="dot" level="danger" />
            <span class="truncate">Program Files</span>
          </span>
          <span class="num shrink-0">68 GB</span>
        </div>

        <div class="flex-1 min-h-0 flex flex-col gap-[3px]">
          <div class="flex-[35] min-h-0 flex gap-[3px]">
            <div class="flex-[21] min-w-0 rounded-sm p-2 overflow-hidden bg-cat-apps text-tile-foreground flex flex-col gap-0.5">
              <span class="text-xs font-semibold flex items-center gap-1 min-w-0">
                <SafetyBadge variant="dot" level="danger" />
                <span class="truncate">Adobe</span>
              </span>
              <span class="num text-[11px]">21,0 GB</span>
            </div>
            <div class="flex-[14] min-w-0 rounded-sm p-2 overflow-hidden bg-cat-apps/85 text-tile-foreground flex flex-col gap-0.5">
              <span class="text-xs font-semibold flex items-center gap-1 min-w-0">
                <SafetyBadge variant="dot" level="danger" />
                <span class="truncate">JetBrains</span>
              </span>
              <span class="num text-[11px]">14,0 GB</span>
            </div>
          </div>

          <div class="flex-[33] min-h-0 flex gap-[3px]">
            <div class="flex-[10] min-w-0 rounded-sm p-1.5 overflow-hidden bg-cat-apps/90 text-tile-foreground flex flex-col gap-0.5">
              <span class="text-[11px] font-semibold flex items-center gap-1 min-w-0">
                <SafetyBadge variant="dot" level="danger" />
                <span class="truncate">Otros</span>
              </span>
              <span class="num text-[10px]">10 GB</span>
            </div>
            <div class="flex-[9] min-w-0 rounded-sm p-1.5 overflow-hidden bg-cat-apps/75 text-tile-foreground flex flex-col gap-0.5">
              <span class="text-[11px] font-semibold flex items-center gap-1 min-w-0">
                <SafetyBadge variant="dot" level="danger" />
                <span class="truncate">Office</span>
              </span>
              <span class="num text-[10px]">9 GB</span>
            </div>
            <div class="flex-[8] min-w-0 rounded-sm p-1.5 overflow-hidden bg-cat-apps/85 text-tile-foreground flex flex-col gap-0.5">
              <span class="text-[11px] font-semibold flex items-center gap-1 min-w-0">
                <SafetyBadge variant="dot" level="danger" />
                <span class="truncate">Docker</span>
              </span>
              <span class="num text-[10px]">8 GB</span>
            </div>
            <div class="flex-[6] min-w-0 rounded-sm p-1.5 overflow-hidden bg-cat-apps/70 text-tile-foreground flex flex-col gap-0.5">
              <span class="text-[11px] font-semibold flex items-center gap-1 min-w-0">
                <SafetyBadge variant="dot" level="danger" />
                <span class="truncate">NVIDIA</span>
              </span>
              <span class="num text-[10px]">6 GB</span>
            </div>
          </div>
        </div>
      </div>
    </div>

    <!-- Bottom right tiles -->
    <div class="absolute p-[3px] left-[38.2%] top-[55.8%] w-[19.5%] h-[44.2%]">
      <button
        type="button"
        class="w-full h-full text-left rounded-[9px] p-2.5 overflow-hidden bg-cat-system text-tile-foreground flex flex-col gap-0.5 hover:brightness-108 transition duration-150 cursor-pointer"
        :class="tileRing('win')"
        @click="scanStore.selectItem('win')"
      >
        <span class="flex items-center gap-1 text-[13px] font-semibold min-w-0 w-full">
          <Lock class="size-3 shrink-0" :stroke-width="1.8" />
          <SafetyBadge variant="dot" level="danger" />
          <span class="truncate">Windows</span>
        </span>
        <span class="num text-xs">41,0 GB</span>
      </button>
    </div>

    <div class="absolute p-[3px] left-[57.7%] top-[55.8%] w-[11.4%] h-[44.2%]">
      <div class="h-full rounded-[9px] p-2 overflow-hidden bg-cat-apps/85 text-tile-foreground flex flex-col gap-0.5">
        <span class="text-xs font-semibold flex items-center gap-1 min-w-0">
          <SafetyBadge variant="dot" level="danger" />
          <span class="truncate">Program Files (x86)</span>
        </span>
        <span class="num text-[11px]">24 GB</span>
      </div>
    </div>

    <div class="absolute p-[3px] left-[69.1%] top-[55.8%] w-[10.5%] h-[44.2%]">
      <div class="h-full rounded-[9px] p-2 overflow-hidden bg-cat-apps/75 text-tile-foreground flex flex-col gap-0.5">
        <span class="text-xs font-semibold flex items-center gap-1 min-w-0">
          <SafetyBadge variant="dot" level="danger" />
          <span class="truncate">ProgramData</span>
        </span>
        <span class="num text-[11px]">22 GB</span>
      </div>
    </div>

    <div class="absolute p-[3px] left-[79.6%] top-[55.8%] w-[7.6%] h-[44.2%]">
      <div class="h-full rounded-[9px] p-1.5 overflow-hidden bg-cat-system/85 text-tile-foreground flex flex-col gap-0.5">
        <span class="text-[11px] font-semibold flex items-center gap-1 min-w-0">
          <SafetyBadge variant="dot" level="danger" />
          <span class="truncate">pagefile</span>
        </span>
        <span class="num text-[10px]">16 GB</span>
      </div>
    </div>

    <div class="absolute p-[3px] left-[87.2%] top-[55.8%] w-[6.1%] h-[44.2%]">
      <div class="h-full rounded-[9px] p-1.5 overflow-hidden bg-cat-system/75 text-tile-foreground flex flex-col gap-0.5">
        <span class="text-[11px] font-semibold flex items-center gap-1 min-w-0">
          <SafetyBadge variant="dot" level="danger" />
          <span class="truncate">hiberfil</span>
        </span>
        <span class="num text-[10px]">12,8</span>
      </div>
    </div>

    <div class="absolute p-[3px] left-[93.3%] top-[55.8%] w-[6.7%] h-[44.2%]">
      <div class="h-full rounded-[9px] p-1.5 overflow-hidden bg-cat-other text-tile-foreground flex flex-col gap-0.5">
        <span class="text-[11px] font-semibold flex items-center gap-1 min-w-0">
          <SafetyBadge variant="dot" level="care" />
          <span class="truncate">Otros</span>
        </span>
        <span class="num text-[10px]">14 GB</span>
      </div>
    </div>
  </div>
</template>
