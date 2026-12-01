<script setup lang="ts">
import { onMounted } from "vue";
import { RouterLink } from "vue-router";
import {
  ArrowLeft,
  ArrowUp,
  Columns2,
  HardDrive,
  LayoutGrid,
  ListTree,
  RefreshCw,
  Search,
  SlidersHorizontal,
} from "@lucide/vue";
import Suggestions from "@/components/Suggestions.vue";
import DetailsPanel from "@/components/DetailsPanel.vue";
import Treemap from "@/components/Treemap.vue";
import TreeView from "@/components/TreeView.vue";
import SafetyBadge from "@/components/SafetyBadge.vue";
import ScanProgressPanel from "@/components/ScanProgressPanel.vue";
import StatusBar from "@/components/StatusBar.vue";
import { useScanStore } from "@/stores/scan";
import { useUiStore, type ViewMode } from "@/stores/ui";
import { CATEGORY_META } from "@/lib/colors";
import { formatBytes } from "@/lib/format";

const scanStore = useScanStore();
const uiStore = useUiStore();

onMounted(() => {
  if (scanStore.drives.length === 0) {
    void scanStore.loadDrives();
  }
});

const viewOptions: Array<{ id: ViewMode; label: string }> = [
  { id: "map", label: "Mapa" },
  { id: "tree", label: "Árbol" },
  { id: "both", label: "Ambos" },
];

function drivePercent(used: number, total: number): number {
  if (total <= 0) return 0;
  return Math.min(100, Math.round((used / total) * 100));
}
</script>

<template>
  <div class="flex-1 min-h-0 flex flex-col overflow-hidden">
    <!-- Toolbar -->
    <div class="shrink-0 flex flex-wrap items-center gap-3 px-4 py-2.5 border-b border-border bg-background">
      <div class="flex gap-1">
        <RouterLink
          to="/"
          aria-label="Atrás"
          class="size-9 rounded-md inline-flex items-center justify-center text-text-secondary hover:bg-accent hover:text-foreground transition-colors duration-150"
        >
          <ArrowLeft class="size-4" :stroke-width="1.5" />
        </RouterLink>
        <button
          type="button"
          aria-label="Subir un nivel"
          class="size-9 rounded-md inline-flex items-center justify-center text-text-secondary hover:bg-accent hover:text-foreground transition-colors duration-150 cursor-pointer"
        >
          <ArrowUp class="size-4" :stroke-width="1.5" />
        </button>
      </div>

      <nav aria-label="Ruta" class="flex items-center gap-1.5 text-[13px] text-muted-foreground min-w-0">
        <RouterLink
          to="/"
          class="inline-flex items-center gap-1.5 px-2.5 py-1.5 rounded-md bg-surface-2 text-foreground num text-xs hover:bg-accent transition-colors duration-150 truncate max-w-[260px]"
        >
          <HardDrive class="size-3.5 shrink-0" :stroke-width="1.5" />
          <span class="truncate">{{ scanStore.targetPath }}</span>
        </RouterLink>
      </nav>

      <label
        class="flex-1 min-w-[200px] max-w-[420px] flex items-center gap-2 h-9 px-3 rounded-lg bg-card border border-border-strong text-muted-foreground focus-within:border-ring transition-colors duration-150"
      >
        <Search class="size-4 shrink-0" :stroke-width="1.5" />
        <span class="sr-only">Buscar</span>
        <input
          v-model="scanStore.searchQuery"
          type="search"
          placeholder="Buscar archivos, carpetas o extensiones (.mp4, .zip…)"
          class="flex-1 min-w-0 bg-transparent border-0 outline-none text-foreground text-[13px] placeholder:text-muted-foreground"
        />
        <kbd class="num text-[11px] text-muted-foreground border border-border-strong rounded px-1.5 py-0.5 shrink-0">
          Ctrl K
        </kbd>
      </label>

      <div class="flex-1 hidden lg:block" />

      <div
        role="group"
        aria-label="Tipo de vista"
        class="flex p-[3px] gap-0.5 rounded-lg bg-card border border-border"
      >
        <button
          v-for="opt in viewOptions"
          :key="opt.id"
          type="button"
          :aria-pressed="uiStore.activeView === opt.id"
          class="h-[30px] px-3 rounded-[7px] text-[13px] font-medium inline-flex items-center gap-1.5 transition-colors duration-150 cursor-pointer"
          :class="
            uiStore.activeView === opt.id
              ? 'bg-surface-2 text-foreground'
              : 'bg-transparent text-muted-foreground hover:text-foreground'
          "
          @click="uiStore.setView(opt.id)"
        >
          <LayoutGrid v-if="opt.id === 'map'" class="size-3.5" :stroke-width="1.5" />
          <ListTree v-else-if="opt.id === 'tree'" class="size-3.5" :stroke-width="1.5" />
          <Columns2 v-else class="size-3.5" :stroke-width="1.5" />
          {{ opt.label }}
        </button>
      </div>

      <button
        type="button"
        class="h-9 px-3 rounded-lg bg-card text-text-secondary border border-border text-[13px] inline-flex items-center gap-1.5 hover:bg-accent hover:text-foreground transition-colors duration-150 cursor-pointer"
      >
        <SlidersHorizontal class="size-3.5" :stroke-width="1.5" />
        Filtros
      </button>

      <button
        type="button"
        :disabled="scanStore.scanStatus === 'scanning'"
        class="h-9 px-3 rounded-lg bg-card text-text-secondary border border-border text-[13px] inline-flex items-center gap-1.5 hover:bg-accent hover:text-foreground transition-colors duration-150 cursor-pointer disabled:opacity-50"
        @click="scanStore.startScan()"
      >
        <RefreshCw
          class="size-3.5"
          :class="{ 'animate-spin': scanStore.scanStatus === 'scanning' }"
          :stroke-width="1.5"
        />
        Reescanear
      </button>
    </div>

    <!-- 3-column workspace -->
    <div class="flex-1 min-h-0 flex flex-col lg:flex-row overflow-y-auto lg:overflow-hidden overflow-x-hidden">
      <!-- Left sidebar -->
      <aside
        class="w-full lg:w-[232px] xl:w-[252px] shrink-0 p-4 border-b lg:border-b-0 lg:border-r border-border bg-sidebar flex flex-col gap-5 overflow-y-auto overflow-x-hidden"
      >
        <section class="flex flex-col gap-2">
          <h2 class="text-[11px] font-semibold uppercase tracking-[0.08em] text-muted-foreground">
            Unidades
          </h2>

          <button
            v-for="drive in scanStore.drives"
            :key="drive.mountPoint"
            type="button"
            class="w-full text-left p-3 rounded-xl border flex flex-col gap-2 transition-colors duration-150 cursor-pointer"
            :class="
              scanStore.activeDriveLetter === drive.letter
                ? 'bg-surface-2 border-primary'
                : 'bg-card border-border hover:border-border-strong'
            "
            @click="() => { scanStore.selectDrive(drive.letter); void scanStore.startScan(drive.mountPoint); }"
          >
            <div class="flex justify-between items-baseline gap-2">
              <span
                class="text-sm truncate"
                :class="scanStore.activeDriveLetter === drive.letter ? 'font-semibold text-foreground' : 'font-medium text-text-secondary'"
              >
                {{ drive.label }} ({{ drive.letter }})
              </span>
              <span class="num text-xs text-muted-foreground shrink-0">
                {{ drivePercent(drive.usedBytes, drive.totalBytes) }} %
              </span>
            </div>
            <div class="h-1.5 rounded-full bg-background overflow-hidden">
              <div
                class="h-full rounded-full"
                :class="scanStore.activeDriveLetter === drive.letter ? 'bg-primary' : 'bg-muted-foreground'"
                :style="{ width: `${drivePercent(drive.usedBytes, drive.totalBytes)}%` }"
              />
            </div>
            <span class="num text-xs text-muted-foreground">
              {{ formatBytes(drive.usedBytes) }} de {{ formatBytes(drive.totalBytes) }} · {{ drive.kind }}
            </span>
          </button>

          <RouterLink
            to="/"
            class="text-[13px] text-primary hover:underline mt-0.5"
          >
            Cambiar de disco o carpeta
          </RouterLink>
        </section>

        <Suggestions />
      </aside>

      <!-- Center panel -->
      <main class="flex-1 min-w-0 p-4 lg:p-5 flex flex-col gap-3.5 overflow-y-auto overflow-x-hidden">
        <ScanProgressPanel
          v-if="
            scanStore.scanStatus === 'scanning' ||
            scanStore.scanStatus === 'cancelled' ||
            scanStore.scanStatus === 'error'
          "
        />

        <template v-else>
          <div class="flex flex-wrap items-end justify-between gap-3">
            <div class="flex flex-col gap-0.5">
              <span class="text-xs text-muted-foreground">
                {{ scanStore.scanStats ? "Escaneo real completado" : "Vista previa con datos de ejemplo" }}
              </span>
              <h1 class="font-display text-[26px] font-semibold leading-8 tracking-[-0.02em] text-foreground break-all">
                {{ scanStore.targetPath }}
                <span class="text-muted-foreground font-medium text-xl">
                  <template v-if="scanStore.scanStats">
                    {{ formatBytes(scanStore.scanStats.totalBytes) }} indexados
                  </template>
                  <template v-else>
                    {{ formatBytes(scanStore.activeDrive.usedBytes) }} usados de {{ formatBytes(scanStore.activeDrive.totalBytes) }}
                  </template>
                </span>
              </h1>
            </div>

            <div class="flex flex-wrap items-center gap-x-3.5 gap-y-1.5 text-xs text-text-secondary">
              <span class="text-muted-foreground">¿Se puede borrar?</span>
              <span class="inline-flex items-center gap-1.5">
                <SafetyBadge variant="dot" level="safe" />
                Sí
              </span>
              <span class="inline-flex items-center gap-1.5">
                <SafetyBadge variant="dot" level="care" />
                Con cuidado
              </span>
              <span class="inline-flex items-center gap-1.5">
                <SafetyBadge variant="dot" level="danger" />
                No
              </span>
            </div>
          </div>

          <!-- Category distribution bar -->
          <div class="flex flex-col gap-2">
            <div
              role="img"
              aria-label="Uso del disco por tipo"
              class="flex gap-0.5 h-2.5 rounded-md overflow-hidden bg-surface-2"
            >
              <div
                v-for="share in scanStore.categoryShares"
                :key="share.label"
                :class="CATEGORY_META[share.category].bgClass"
                :style="{ width: `${share.percent}%` }"
              />
            </div>

            <div class="flex flex-wrap gap-x-4 gap-y-1.5 text-xs text-text-secondary">
              <span
                v-for="share in scanStore.categoryShares"
                :key="share.label"
                class="inline-flex items-center gap-1.5"
              >
                <span
                  class="size-2 rounded-[2px] shrink-0"
                  :class="CATEGORY_META[share.category].bgClass"
                />
                {{ share.label }}
                <span class="num text-muted-foreground">{{ share.sizeGb }} GB</span>
              </span>
            </div>
          </div>

          <!-- Active visualization -->
          <Treemap v-if="uiStore.activeView === 'map'" />

          <TreeView v-else-if="uiStore.activeView === 'tree'" />

          <div v-else class="flex flex-col xl:flex-row gap-3 items-stretch">
            <div class="w-full xl:w-[240px] 2xl:w-[290px] shrink-0">
              <TreeView compact />
            </div>
            <div class="flex-1 min-w-0">
              <Treemap />
            </div>
          </div>
        </template>
      </main>

      <!-- Right details panel -->
      <DetailsPanel />
    </div>

    <StatusBar />
  </div>
</template>
