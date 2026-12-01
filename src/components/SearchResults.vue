<script setup lang="ts">
import { computed } from "vue";
import { File, Folder, Loader2, Search, X } from "@lucide/vue";
import SafetyBadge from "@/components/SafetyBadge.vue";
import { useScanStore } from "@/stores/scan";
import type { SearchResultItem } from "@/lib/bindings";
import {
  CATEGORY_META,
  categoryKeyFromIndex,
  safetyLevelFromIndex,
} from "@/lib/colors";
import { formatBytes, formatCount, formatEpochDate } from "@/lib/format";

const emit = defineEmits<{
  contextmenuNode: [payload: { nodeId: number; x: number; y: number }];
}>();

const scanStore = useScanStore();

const items = computed(() => scanStore.searchResponse?.items ?? []);
const totalMatches = computed(() => scanStore.searchResponse?.totalMatches ?? 0);
const durationMs = computed(() => scanStore.searchResponse?.durationMs ?? 0);

function handleSelect(item: SearchResultItem): void {
  scanStore.selectRealNodeById(item.id);
}

async function handleOpenLocation(item: SearchResultItem): Promise<void> {
  const targetFolderId = item.isDir ? item.id : item.parentId;
  scanStore.clearSearch();
  if (targetFolderId !== scanStore.currentNodeId) {
    await scanStore.enterNode(targetFolderId);
  }
  if (!item.isDir) {
    scanStore.selectRealNodeById(item.id);
  }
}

function handleContextMenu(event: MouseEvent, item: SearchResultItem): void {
  scanStore.selectRealNodeById(item.id);
  emit("contextmenuNode", {
    nodeId: item.id,
    x: event.clientX,
    y: event.clientY,
  });
}
</script>

<template>
  <section
    aria-label="Resultados de búsqueda"
    class="flex-1 min-h-0 flex flex-col border border-border rounded-xl bg-card overflow-hidden"
  >
    <!-- Cabecera de resultados -->
    <div
      class="shrink-0 flex flex-wrap items-center justify-between gap-2 px-4 py-2.5 border-b border-border bg-surface-2/60"
    >
      <div class="flex items-center gap-2 text-xs text-text-secondary">
        <Loader2 v-if="scanStore.searchLoading" class="size-3.5 animate-spin text-primary" />
        <Search v-else class="size-3.5 text-primary" :stroke-width="1.6" />
        <span v-if="scanStore.searchLoading">Buscando en el índice…</span>
        <span v-else class="num">
          <template v-if="totalMatches > items.length">
            Mostrando los {{ formatCount(items.length) }} más grandes de
            {{ formatCount(totalMatches) }} resultados
          </template>
          <template v-else>
            {{ formatCount(totalMatches) }}
            {{ totalMatches === 1 ? "resultado" : "resultados" }}
          </template>
          <span class="text-muted-foreground"> · {{ durationMs }} ms</span>
        </span>
      </div>

      <button
        type="button"
        class="inline-flex items-center gap-1 text-xs text-muted-foreground hover:text-foreground transition-colors cursor-pointer"
        @click="scanStore.clearSearch()"
      >
        <X class="size-3.5" :stroke-width="1.6" />
        Cerrar búsqueda (Esc)
      </button>
    </div>

    <!-- Sin resultados -->
    <div
      v-if="!scanStore.searchLoading && items.length === 0"
      class="flex-1 flex flex-col items-center justify-center gap-1.5 p-8 text-center"
    >
      <p class="text-sm font-medium text-foreground">Sin coincidencias</p>
      <p class="text-xs text-muted-foreground max-w-sm">
        Prueba con otro texto, quita algún filtro o baja el tamaño mínimo.
      </p>
    </div>

    <!-- Lista de resultados -->
    <div v-else class="flex-1 overflow-y-auto overflow-x-hidden divide-y divide-border/60">
      <button
        v-for="item in items"
        :key="item.id"
        type="button"
        class="w-full text-left grid grid-cols-[minmax(0,1fr)_88px_96px] gap-3 items-center px-4 py-2.5 border-l-2 transition-colors duration-100 cursor-pointer"
        :class="
          scanStore.selectedNodeId === item.id
            ? 'bg-primary/15 border-primary'
            : 'bg-transparent border-transparent hover:bg-surface-2'
        "
        @click="handleSelect(item)"
        @dblclick="handleOpenLocation(item)"
        @contextmenu.prevent="handleContextMenu($event, item)"
      >
        <div class="flex flex-col gap-0.5 min-w-0">
          <div class="flex items-center gap-1.5 min-w-0">
            <span
              class="size-2 rounded-[2px] shrink-0"
              :class="CATEGORY_META[categoryKeyFromIndex(item.category)].bgClass"
            />
            <Folder
              v-if="item.isDir"
              class="size-3.5 shrink-0 text-primary/80"
              :stroke-width="1.6"
            />
            <File
              v-else
              class="size-3.5 shrink-0 text-muted-foreground"
              :stroke-width="1.5"
            />
            <span class="text-[13px] font-medium text-foreground truncate">
              {{ item.name }}
            </span>
            <SafetyBadge variant="dot" :level="safetyLevelFromIndex(item.safety)" />
          </div>
          <span class="num text-[11px] text-muted-foreground truncate">
            {{ item.path }}
          </span>
        </div>

        <span class="text-right num text-xs font-medium text-foreground">
          {{ formatBytes(item.size) }}
        </span>

        <span class="text-right text-xs text-muted-foreground truncate">
          {{ formatEpochDate(item.modified) }}
        </span>
      </button>
    </div>
  </section>
</template>
