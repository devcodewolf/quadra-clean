<script setup lang="ts">
import { Check } from "@lucide/vue";
import { useScanStore } from "@/stores/scan";
import { useBasketStore } from "@/stores/basket";
import { CATEGORY_META } from "@/lib/colors";
import { formatGb } from "@/lib/format";

const scanStore = useScanStore();
const basketStore = useBasketStore();
</script>

<template>
  <section class="flex flex-col gap-2">
    <div class="flex items-baseline justify-between">
      <h2 class="text-[11px] font-semibold uppercase tracking-[0.08em] text-muted-foreground">
        Limpieza sugerida
      </h2>
      <span class="num text-xs text-safe">
        {{ formatGb(scanStore.suggestionsTotalGb) }}
      </span>
    </div>

    <button
      v-for="suggestion in scanStore.suggestions"
      :key="suggestion.itemId"
      type="button"
      class="w-full text-left flex gap-2.5 items-start p-3 rounded-xl border transition-colors duration-150 cursor-pointer"
      :class="
        scanStore.selectedItemId === suggestion.itemId
          ? 'bg-surface-2 border-border-strong'
          : 'bg-card border-border hover:border-border-strong'
      "
      @click="scanStore.selectItem(suggestion.itemId)"
    >
      <span
        class="size-2.5 mt-1 rounded-[3px] shrink-0"
        :class="CATEGORY_META[suggestion.item.category].bgClass"
      />
      <span class="flex-1 min-w-0 flex flex-col gap-0.5">
        <span class="flex justify-between gap-2 items-baseline">
          <span class="font-medium text-[13px] text-foreground truncate">
            {{ suggestion.item.name }}
          </span>
          <span class="num text-xs text-foreground shrink-0">
            {{ formatGb(suggestion.item.sizeGb) }}
          </span>
        </span>
        <span class="text-xs text-muted-foreground">
          {{ suggestion.subtitle }}
        </span>
        <span
          v-if="basketStore.isInBasket(suggestion.itemId)"
          class="inline-flex items-center gap-1 mt-1 text-[11px] text-safe"
        >
          <Check class="size-3" :stroke-width="2" />
          En la cesta
        </span>
      </span>
    </button>
  </section>
</template>
