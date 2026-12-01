<script setup lang="ts">
import { ChevronRight } from "@lucide/vue";
import SafetyBadge from "@/components/SafetyBadge.vue";
import { useScanStore } from "@/stores/scan";
import { CATEGORY_META } from "@/lib/colors";
import { formatCount, formatGb, formatPercent } from "@/lib/format";

interface Props {
  compact?: boolean;
}

const props = withDefaults(defineProps<Props>(), {
  compact: false,
});

const scanStore = useScanStore();

const MAX_ROW_GB = 182;

function barWidth(sizeGb: number): string {
  return `${Math.max(2, (sizeGb / MAX_ROW_GB) * 100).toFixed(1)}%`;
}
</script>

<template>
  <div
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
        class="w-full text-left items-center transition-colors duration-150 cursor-pointer hover:bg-surface-2"
        :class="[
          props.compact
            ? 'grid grid-cols-[minmax(0,1fr)_68px] gap-2 px-3 py-1.5'
            : 'grid grid-cols-[minmax(0,1fr)_100px_76px] xl:grid-cols-[minmax(0,1fr)_120px_80px_58px_82px_96px] gap-2.5 px-3.5 py-1.5',
          row.itemId && row.itemId === scanStore.selectedItemId ? 'bg-surface-2' : 'bg-transparent',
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
              :style="{ width: barWidth(row.sizeGb) }"
            />
          </span>
          <span class="text-right num text-xs text-foreground">
            {{ formatGb(row.sizeGb) }}
          </span>
          <span class="hidden xl:block text-right num text-xs text-muted-foreground">
            {{ formatPercent(row.sizeGb, scanStore.activeDrive.usedGb) }}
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
