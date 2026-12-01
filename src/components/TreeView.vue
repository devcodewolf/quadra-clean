<script setup lang="ts">
import { computed, ref, watch } from "vue";
import { useVirtualizer } from "@tanstack/vue-virtual";
import {
  ArrowDown,
  ArrowUp,
  ChevronRight,
  File,
  Folder,
  FolderOpen,
  Loader2,
} from "@lucide/vue";
import SafetyBadge from "@/components/SafetyBadge.vue";
import { useScanStore } from "@/stores/scan";
import { useVirtualTree, type FlatTreeRow } from "@/composables/useVirtualTree";
import {
  CATEGORY_META,
  categoryKeyFromIndex,
  safetyLevelFromIndex,
} from "@/lib/colors";
import {
  formatBytes,
  formatCount,
  formatEpochDate,
  formatGb,
  formatPercent,
} from "@/lib/format";
import type { ChildNode, SortBy } from "@/lib/bindings";

interface Props {
  compact?: boolean;
}

const props = withDefaults(defineProps<Props>(), {
  compact: false,
});

const emit = defineEmits<{
  contextmenuNode: [payload: { nodeId: number; x: number; y: number }];
}>();

const scanStore = useScanStore();
const { flatRows, rootLoading, currentFolderSize, toggleExpand, collapseNode, loadMore } =
  useVirtualTree();

const scrollContainerRef = ref<HTMLElement | null>(null);

const rowCount = computed(() => flatRows.value.length);

const rowVirtualizer = useVirtualizer(
  computed(() => ({
    count: rowCount.value,
    getScrollElement: () => scrollContainerRef.value,
    estimateSize: () => 34,
    overscan: 14,
  })),
);

const virtualItems = computed(() => rowVirtualizer.value.getVirtualItems());
const totalHeight = computed(() => rowVirtualizer.value.getTotalSize());

watch(
  () => scanStore.selectedNodeId,
  (nextId) => {
    if (nextId === null) return;
    const idx = flatRows.value.findIndex(
      (r) => r.kind === "node" && r.node.id === nextId,
    );
    if (idx >= 0) {
      rowVirtualizer.value.scrollToIndex(idx, { align: "auto" });
    }
  },
);

const MAX_MOCK_ROW_GB = 182;

function mockBarWidth(sizeGb: number): string {
  return `${Math.max(2, (sizeGb / MAX_MOCK_ROW_GB) * 100).toFixed(1)}%`;
}

function realBarWidth(size: number, parentSize: number): string {
  const base = parentSize > 0 ? parentSize : currentFolderSize.value;
  if (base <= 0 || size <= 0) return "0%";
  return `${Math.max(1.5, Math.min(100, (size / base) * 100)).toFixed(1)}%`;
}

function isSortActive(col: SortBy): boolean {
  return scanStore.sortBy === col;
}

function handleRowClick(node: ChildNode): void {
  scanStore.selectRealNode(node);
}

function handleRowDblClick(node: ChildNode): void {
  if (!node.isDir) return;
  void scanStore.enterNode(node.id);
}

function handleRowContextMenu(event: MouseEvent, node: ChildNode): void {
  scanStore.selectRealNode(node);
  emit("contextmenuNode", {
    nodeId: node.id,
    x: event.clientX,
    y: event.clientY,
  });
}

function findSelectedRowIndex(): number {
  if (scanStore.selectedNodeId === null) return -1;
  return flatRows.value.findIndex(
    (r) => r.kind === "node" && r.node.id === scanStore.selectedNodeId,
  );
}

function handleKeydown(event: KeyboardEvent): void {
  if (!scanStore.hasRealIndex) return;

  if (event.key === "Backspace") {
    event.preventDefault();
    void scanStore.goUp();
    return;
  }

  const rows = flatRows.value;
  if (rows.length === 0) return;

  const currentIdx = findSelectedRowIndex();

  if (event.key === "ArrowDown") {
    event.preventDefault();
    let nextIdx = currentIdx < 0 ? 0 : Math.min(rows.length - 1, currentIdx + 1);
    while (nextIdx < rows.length && rows[nextIdx].kind !== "node") {
      nextIdx += 1;
    }
    const target = rows[nextIdx];
    if (target && target.kind === "node") {
      scanStore.selectRealNode(target.node);
      rowVirtualizer.value.scrollToIndex(nextIdx, { align: "auto" });
    }
    return;
  }

  if (event.key === "ArrowUp") {
    event.preventDefault();
    let prevIdx = currentIdx <= 0 ? 0 : currentIdx - 1;
    while (prevIdx >= 0 && rows[prevIdx].kind !== "node") {
      prevIdx -= 1;
    }
    const target = rows[prevIdx];
    if (target && target.kind === "node") {
      scanStore.selectRealNode(target.node);
      rowVirtualizer.value.scrollToIndex(prevIdx, { align: "auto" });
    }
    return;
  }

  const currentRow: FlatTreeRow | undefined = rows[currentIdx];
  if (!currentRow || currentRow.kind !== "node") return;

  if (event.key === "Enter") {
    event.preventDefault();
    if (currentRow.node.isDir) {
      void scanStore.enterNode(currentRow.node.id);
    }
    return;
  }

  if (event.key === "ArrowRight") {
    event.preventDefault();
    if (currentRow.node.isDir && currentRow.node.hasChildren && !currentRow.expanded) {
      void toggleExpand(currentRow.node);
    }
    return;
  }

  if (event.key === "ArrowLeft") {
    event.preventDefault();
    if (currentRow.expanded) {
      collapseNode(currentRow.node.id);
    } else {
      void scanStore.goUp();
    }
  }
}
</script>

<template>
  <!-- Árbol real virtualizado (cuando ya hay un escaneo completado) -->
  <div
    v-if="scanStore.hasRealIndex"
    ref="scrollContainerRef"
    tabindex="0"
    aria-label="Árbol de carpetas y archivos"
    class="border border-border rounded-xl bg-card overflow-y-auto overflow-x-hidden focus:outline-none focus-visible:ring-1 focus-visible:ring-ring flex-1 min-h-0"
    :class="props.compact ? 'h-full' : 'min-h-[360px]'"
    @keydown="handleKeydown"
  >
    <!-- Cabecera ordenable -->
    <div
      v-if="!props.compact"
      class="grid grid-cols-[minmax(0,1fr)_100px_84px] xl:grid-cols-[minmax(0,1fr)_120px_84px_62px_84px_104px] gap-2.5 px-3.5 py-2.5 text-[11px] font-semibold tracking-[0.06em] uppercase text-muted-foreground border-b border-border sticky top-0 bg-card z-10 select-none"
    >
      <button
        type="button"
        class="inline-flex items-center gap-1 text-left hover:text-foreground transition-colors cursor-pointer"
        @click="scanStore.toggleSort('name')"
      >
        Nombre
        <template v-if="isSortActive('name')">
          <ArrowDown v-if="scanStore.sortDir === 'desc'" class="size-3" />
          <ArrowUp v-else class="size-3" />
        </template>
      </button>

      <span>Proporción</span>

      <button
        type="button"
        class="inline-flex items-center justify-end gap-1 hover:text-foreground transition-colors cursor-pointer"
        @click="scanStore.toggleSort('size')"
      >
        Tamaño
        <template v-if="isSortActive('size')">
          <ArrowDown v-if="scanStore.sortDir === 'desc'" class="size-3" />
          <ArrowUp v-else class="size-3" />
        </template>
      </button>

      <span class="hidden xl:block text-right">Carpeta</span>
      <span class="hidden xl:block text-right">Archivos</span>

      <button
        type="button"
        class="hidden xl:inline-flex items-center gap-1 text-left hover:text-foreground transition-colors cursor-pointer"
        @click="scanStore.toggleSort('modified')"
      >
        Modificado
        <template v-if="isSortActive('modified')">
          <ArrowDown v-if="scanStore.sortDir === 'desc'" class="size-3" />
          <ArrowUp v-else class="size-3" />
        </template>
      </button>
    </div>

    <!-- Estado cargando / vacío -->
    <div
      v-if="rootLoading && flatRows.length === 0"
      class="flex items-center justify-center gap-2 py-12 text-sm text-muted-foreground"
    >
      <Loader2 class="size-4 animate-spin" />
      Cargando carpeta…
    </div>

    <div
      v-else-if="flatRows.length === 0"
      class="py-12 text-center text-sm text-muted-foreground"
    >
      Esta carpeta está vacía o no contiene elementos visibles.
    </div>

    <!-- Lista virtualizada -->
    <div
      v-else
      class="relative w-full"
      :style="{ height: `${totalHeight}px` }"
    >
      <div
        v-for="vItem in virtualItems"
        :key="flatRows[vItem.index].key"
        class="absolute left-0 top-0 w-full"
        :style="{
          height: `${vItem.size}px`,
          transform: `translateY(${vItem.start}px)`,
        }"
      >
        <!-- Fila normal (carpeta o archivo) -->
        <div
          v-if="flatRows[vItem.index].kind === 'node'"
          role="treeitem"
          :aria-selected="scanStore.selectedNodeId === (flatRows[vItem.index] as Extract<FlatTreeRow, { kind: 'node' }>).node.id"
          class="h-full w-full items-center transition-colors duration-100 cursor-pointer border-l-2 select-none"
          :class="[
            props.compact
              ? 'grid grid-cols-[minmax(0,1fr)_72px] gap-2 px-3'
              : 'grid grid-cols-[minmax(0,1fr)_100px_84px] xl:grid-cols-[minmax(0,1fr)_120px_84px_62px_84px_104px] gap-2.5 px-3.5',
            scanStore.selectedNodeId === (flatRows[vItem.index] as Extract<FlatTreeRow, { kind: 'node' }>).node.id
              ? 'bg-primary/15 border-primary text-foreground'
              : 'bg-transparent border-transparent hover:bg-surface-2',
          ]"
          @click="handleRowClick((flatRows[vItem.index] as Extract<FlatTreeRow, { kind: 'node' }>).node)"
          @dblclick="handleRowDblClick((flatRows[vItem.index] as Extract<FlatTreeRow, { kind: 'node' }>).node)"
          @contextmenu.prevent="handleRowContextMenu($event, (flatRows[vItem.index] as Extract<FlatTreeRow, { kind: 'node' }>).node)"
        >
          <span
            class="flex items-center gap-1.5 min-w-0"
            :style="{ paddingLeft: `${(flatRows[vItem.index] as Extract<FlatTreeRow, { kind: 'node' }>).depth * 16}px` }"
          >
            <button
              v-if="(flatRows[vItem.index] as Extract<FlatTreeRow, { kind: 'node' }>).node.isDir && (flatRows[vItem.index] as Extract<FlatTreeRow, { kind: 'node' }>).node.hasChildren"
              type="button"
              :aria-label="(flatRows[vItem.index] as Extract<FlatTreeRow, { kind: 'node' }>).expanded ? 'Colapsar carpeta' : 'Expandir carpeta'"
              class="size-5 -ml-1 rounded inline-flex items-center justify-center text-muted-foreground hover:bg-accent hover:text-foreground shrink-0 cursor-pointer"
              @click.stop="toggleExpand((flatRows[vItem.index] as Extract<FlatTreeRow, { kind: 'node' }>).node)"
            >
              <ChevronRight
                class="size-3.5 transition-transform duration-150"
                :class="{ 'rotate-90': (flatRows[vItem.index] as Extract<FlatTreeRow, { kind: 'node' }>).expanded }"
                :stroke-width="1.8"
              />
            </button>
            <span v-else class="size-4 shrink-0" />

            <FolderOpen
              v-if="(flatRows[vItem.index] as Extract<FlatTreeRow, { kind: 'node' }>).node.isDir && (flatRows[vItem.index] as Extract<FlatTreeRow, { kind: 'node' }>).expanded"
              class="size-3.5 shrink-0 text-primary"
              :stroke-width="1.6"
            />
            <Folder
              v-else-if="(flatRows[vItem.index] as Extract<FlatTreeRow, { kind: 'node' }>).node.isDir"
              class="size-3.5 shrink-0 text-primary/80"
              :stroke-width="1.6"
            />
            <File
              v-else
              class="size-3.5 shrink-0 text-muted-foreground"
              :stroke-width="1.5"
            />

            <span
              class="truncate text-[13px]"
              :class="
                scanStore.selectedNodeId === (flatRows[vItem.index] as Extract<FlatTreeRow, { kind: 'node' }>).node.id ||
                (flatRows[vItem.index] as Extract<FlatTreeRow, { kind: 'node' }>).node.isDir
                  ? 'font-medium text-foreground'
                  : 'font-normal text-text-secondary'
              "
            >
              {{ (flatRows[vItem.index] as Extract<FlatTreeRow, { kind: 'node' }>).node.name }}
            </span>

            <SafetyBadge
              variant="dot"
              :level="safetyLevelFromIndex((flatRows[vItem.index] as Extract<FlatTreeRow, { kind: 'node' }>).node.safety)"
            />
          </span>

          <template v-if="!props.compact">
            <span class="h-1.5 rounded-full bg-surface-2 overflow-hidden">
              <span
                class="block h-full rounded-full"
                :class="CATEGORY_META[categoryKeyFromIndex((flatRows[vItem.index] as Extract<FlatTreeRow, { kind: 'node' }>).node.category)].bgClass"
                :style="{
                  width: realBarWidth(
                    (flatRows[vItem.index] as Extract<FlatTreeRow, { kind: 'node' }>).node.size,
                    (flatRows[vItem.index] as Extract<FlatTreeRow, { kind: 'node' }>).parentSize,
                  ),
                }"
              />
            </span>

            <span class="text-right num text-xs text-foreground">
              {{ formatBytes((flatRows[vItem.index] as Extract<FlatTreeRow, { kind: 'node' }>).node.size) }}
            </span>

            <span class="hidden xl:block text-right num text-xs text-muted-foreground">
              {{
                formatPercent(
                  (flatRows[vItem.index] as Extract<FlatTreeRow, { kind: 'node' }>).node.size,
                  (flatRows[vItem.index] as Extract<FlatTreeRow, { kind: 'node' }>).parentSize,
                )
              }}
            </span>

            <span class="hidden xl:block text-right num text-xs text-muted-foreground">
              {{
                (flatRows[vItem.index] as Extract<FlatTreeRow, { kind: 'node' }>).node.isDir
                  ? formatCount((flatRows[vItem.index] as Extract<FlatTreeRow, { kind: 'node' }>).node.files)
                  : "1"
              }}
            </span>

            <span class="hidden xl:block text-xs text-muted-foreground truncate">
              {{ formatEpochDate((flatRows[vItem.index] as Extract<FlatTreeRow, { kind: 'node' }>).node.modified) }}
            </span>
          </template>

          <template v-else>
            <span class="text-right num text-xs text-text-secondary">
              {{ formatBytes((flatRows[vItem.index] as Extract<FlatTreeRow, { kind: 'node' }>).node.size) }}
            </span>
          </template>
        </div>

        <!-- Fila "Cargar más" para carpetas gigantes (ej. WinSxS) -->
        <button
          v-else
          type="button"
          class="h-full w-full flex items-center gap-2 px-4 text-xs text-primary hover:bg-surface-2 transition-colors cursor-pointer"
          :style="{
            paddingLeft: `${(flatRows[vItem.index] as Extract<FlatTreeRow, { kind: 'loadMore' }>).depth * 16 + 24}px`,
          }"
          @click="loadMore((flatRows[vItem.index] as Extract<FlatTreeRow, { kind: 'loadMore' }>).parentId)"
        >
          <Loader2
            v-if="(flatRows[vItem.index] as Extract<FlatTreeRow, { kind: 'loadMore' }>).loading"
            class="size-3.5 animate-spin"
          />
          <span>
            Cargar más elementos (quedan
            {{ formatCount((flatRows[vItem.index] as Extract<FlatTreeRow, { kind: 'loadMore' }>).remaining) }})…
          </span>
        </button>
      </div>
    </div>
  </div>

  <!-- Fallback con datos de ejemplo antes de hacer el primer escaneo -->
  <div
    v-else
    class="border border-border rounded-xl bg-card overflow-y-auto overflow-x-hidden"
    :class="props.compact ? 'h-[320px] xl:h-[540px]' : 'flex-1 min-h-0'"
  >
    <div class="w-full">
      <div
        v-if="!props.compact"
        class="grid grid-cols-[minmax(0,1fr)_100px_76px] xl:grid-cols-[minmax(0,1fr)_120px_80px_58px_82px_96px] gap-2.5 px-3.5 py-2.5 text-[11px] font-semibold tracking-[0.06em] uppercase text-muted-foreground border-b border-border sticky top-0 bg-card z-10"
      >
        <span>Nombre</span>
        <span>Proporción</span>
        <span class="text-right">Tamaño</span>
        <span class="hidden xl:block text-right">Disco</span>
        <span class="hidden xl:block text-right">Archivos</span>
        <span class="hidden xl:block">Modificado</span>
      </div>

      <button
        v-for="row in scanStore.filteredTreeRows"
        :key="row.id"
        type="button"
        class="w-full text-left items-center transition-colors duration-150 cursor-pointer border-l-2 hover:bg-surface-2"
        :class="[
          props.compact
            ? 'grid grid-cols-[minmax(0,1fr)_68px] gap-2 px-3 py-1.5'
            : 'grid grid-cols-[minmax(0,1fr)_100px_76px] xl:grid-cols-[minmax(0,1fr)_120px_80px_58px_82px_96px] gap-2.5 px-3.5 py-1.5',
          row.itemId && row.itemId === scanStore.selectedItemId
            ? 'bg-primary/15 border-primary'
            : 'bg-transparent border-transparent',
        ]"
        @click="row.itemId && scanStore.selectItem(row.itemId)"
      >
        <span
          class="flex items-center gap-1.5 min-w-0"
          :style="{ paddingLeft: `${row.depth * 14}px` }"
        >
          <ChevronRight
            class="size-3 shrink-0 text-muted-foreground transition-transform duration-150"
            :class="[
              row.expanded ? 'rotate-90' : '',
              row.hasChildren ? 'visible' : 'invisible',
            ]"
            :stroke-width="1.6"
          />
          <span
            class="size-2.5 rounded-[3px] shrink-0"
            :class="CATEGORY_META[row.category].bgClass"
          />
          <span
            class="truncate text-[13px] text-foreground"
            :class="
              row.depth === 0 || (row.itemId && row.itemId === scanStore.selectedItemId)
                ? 'font-semibold'
                : 'font-normal'
            "
          >
            {{ row.name }}
          </span>
          <SafetyBadge variant="dot" :level="row.safety" />
        </span>

        <template v-if="!props.compact">
          <span class="h-1.5 rounded-full bg-surface-2 overflow-hidden">
            <span
              class="block h-full rounded-full"
              :class="CATEGORY_META[row.category].bgClass"
              :style="{ width: mockBarWidth(row.sizeGb) }"
            />
          </span>
          <span class="text-right num text-xs text-foreground">
            {{ formatGb(row.sizeGb) }}
          </span>
          <span class="hidden xl:block text-right num text-xs text-muted-foreground">
            {{ formatPercent(row.sizeGb, scanStore.activeDriveUsedGb) }}
          </span>
          <span class="hidden xl:block text-right num text-xs text-muted-foreground">
            {{ formatCount(row.files) }}
          </span>
          <span class="hidden xl:block text-xs text-muted-foreground truncate">
            {{ row.modified }}
          </span>
        </template>

        <template v-else>
          <span class="text-right num text-xs text-text-secondary">
            {{ formatGb(row.sizeGb) }}
          </span>
        </template>
      </button>
    </div>
  </div>
</template>
