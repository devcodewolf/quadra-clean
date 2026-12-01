<script setup lang="ts">
import { computed } from "vue";
import { RouterLink } from "vue-router";
import { Check, Trash2 } from "@lucide/vue";
import { useScanStore } from "@/stores/scan";
import { useBasketStore } from "@/stores/basket";
import { formatCount, formatGb } from "@/lib/format";

const scanStore = useScanStore();
const basketStore = useBasketStore();

const basketCountLabel = computed(() => {
  const count = basketStore.checkedCount;
  return count === 1 ? "1 elemento" : `${count} elementos`;
});
</script>

<template>
  <footer
    class="shrink-0 flex flex-wrap items-center justify-between gap-3 px-4 py-2.5 border-t border-border bg-titlebar"
  >
    <div class="flex flex-wrap items-center gap-4 text-xs num text-muted-foreground">
      <span class="inline-flex items-center gap-1.5 text-safe">
        <Check class="size-3.5" :stroke-width="2" />
        Escaneo completo · {{ scanStore.stats.durationLabel }}
      </span>
      <span>{{ formatCount(scanStore.stats.files) }} archivos</span>
      <span>{{ formatCount(scanStore.stats.folders) }} carpetas</span>
      <span class="hidden sm:inline">RAM {{ scanStore.stats.ramLabel }}</span>
    </div>

    <div class="flex items-center gap-3.5">
      <span class="inline-flex items-center gap-2 text-[13px] text-text-secondary">
        <Trash2 class="size-4" :stroke-width="1.5" />
        Cesta: {{ basketCountLabel }} ·
        <span class="num font-medium text-foreground">
          {{ formatGb(basketStore.totalCheckedGb) }}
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
