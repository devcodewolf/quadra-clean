<script setup lang="ts">
import { computed } from "vue";
import { RouterLink } from "vue-router";
import { Check, Loader2, ShieldAlert, Trash2 } from "@lucide/vue";
import { useScanStore } from "@/stores/scan";
import { useBasketStore } from "@/stores/basket";
import { formatBytes, formatCount, formatDuration, formatGb } from "@/lib/format";

const scanStore = useScanStore();
const basketStore = useBasketStore();

const basketCountLabel = computed(() => {
  const count = scanStore.hasRealIndex
    ? basketStore.realCheckedCount
    : basketStore.checkedCount;
  return count === 1 ? "1 elemento" : `${count} elementos`;
});

const basketTotalLabel = computed(() => {
  if (scanStore.hasRealIndex) {
    return formatBytes(basketStore.realTotalCheckedBytes);
  }
  return formatGb(basketStore.totalCheckedGb);
});

const displayFiles = computed(() => {
  if (scanStore.scanStatus === "scanning" && scanStore.scanProgress) {
    return scanStore.scanProgress.files;
  }
  return scanStore.scanStats?.files ?? scanStore.stats.files;
});

const displayDirs = computed(() => {
  if (scanStore.scanStatus === "scanning" && scanStore.scanProgress) {
    return scanStore.scanProgress.dirs;
  }
  return scanStore.scanStats?.dirs ?? scanStore.stats.folders;
});

const displayDuration = computed(() => {
  if (scanStore.scanStatus === "scanning" && scanStore.scanProgress) {
    return formatDuration(scanStore.scanProgress.elapsedMs);
  }
  if (scanStore.scanStats) {
    return formatDuration(scanStore.scanStats.durationMs);
  }
  return scanStore.stats.durationLabel;
});

const inaccessibleCount = computed(() => {
  if (scanStore.scanStatus === "scanning" && scanStore.scanProgress) {
    return scanStore.scanProgress.inaccessibleFolders;
  }
  return scanStore.scanStats?.inaccessibleFolders ?? 0;
});

const ramLabel = computed(() => {
  const bytes = scanStore.scanStats?.ramBytes;
  if (!bytes || bytes <= 0) return null;
  return formatBytes(bytes);
});
</script>

<template>
  <footer
    class="shrink-0 flex flex-wrap items-center justify-between gap-3 px-4 py-2.5 border-t border-border bg-titlebar"
  >
    <div class="flex flex-wrap items-center gap-4 text-xs num text-muted-foreground">
      <span
        v-if="scanStore.scanStatus === 'scanning'"
        class="inline-flex items-center gap-1.5 text-primary"
      >
        <Loader2 class="size-3.5 animate-spin" :stroke-width="2" />
        Escaneando… {{ displayDuration }}
      </span>
      <span v-else class="inline-flex items-center gap-1.5 text-safe">
        <Check class="size-3.5" :stroke-width="2" />
        Escaneo completo · {{ displayDuration }}
      </span>

      <span>{{ formatCount(displayFiles) }} archivos</span>
      <span>{{ formatCount(displayDirs) }} carpetas</span>

      <span
        v-if="inaccessibleCount > 0"
        class="inline-flex items-center gap-1 text-care"
        title="Carpetas protegidas por Windows que requieren permisos de administrador para abrirse"
      >
        <ShieldAlert class="size-3.5" :stroke-width="1.6" />
        {{ formatCount(inaccessibleCount) }} sin acceso
      </span>

      <span v-if="ramLabel" class="hidden sm:inline">
        RAM {{ ramLabel }}
      </span>
    </div>

    <div class="flex items-center gap-3.5">
      <span class="inline-flex items-center gap-2 text-[13px] text-text-secondary">
        <Trash2 class="size-4" :stroke-width="1.5" />
        Cesta: {{ basketCountLabel }} ·
        <span class="num font-medium text-foreground">
          {{ basketTotalLabel }}
        </span>
      </span>

      <RouterLink
        to="/cleanup"
        class="inline-flex items-center h-10 px-4 rounded-lg bg-primary text-primary-foreground font-semibold text-sm transition-opacity duration-150 hover:opacity-90"
      >
        Revisar y limpiar
      </RouterLink>
    </div>
  </footer>
</template>
