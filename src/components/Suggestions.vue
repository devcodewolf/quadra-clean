<script setup lang="ts">
import { computed, onMounted } from "vue";
import { Check, Loader2, Plus, Sparkles } from "@lucide/vue";
import type { CleanupSuggestion } from "@/lib/bindings";
import { useScanStore } from "@/stores/scan";
import { useBasketStore } from "@/stores/basket";
import { CATEGORY_META, categoryKeyFromIndex } from "@/lib/colors";
import { formatBytes, formatGb } from "@/lib/format";

const scanStore = useScanStore();
const basketStore = useBasketStore();

const isReal = computed(() => scanStore.hasRealIndex);

onMounted(() => {
  if (isReal.value && scanStore.realSuggestions.length === 0 && !scanStore.suggestionsLoading) {
    void scanStore.loadSuggestions();
  }
});

function isSuggestionSelected(suggestion: CleanupSuggestion): boolean {
  if (scanStore.selectedNodeId === null) return false;
  return suggestion.items.some((item) => item.nodeId === scanStore.selectedNodeId);
}

function handleInspectSuggestion(suggestion: CleanupSuggestion): void {
  const first = suggestion.items[0];
  if (!first) return;
  scanStore.selectRealNodeById(first.nodeId);
}

function handleToggleBasket(suggestion: CleanupSuggestion): void {
  if (!suggestion.canAddToBasket) return;
  basketStore.toggleSuggestionItems(suggestion.items);
}
</script>

<template>
  <section class="flex flex-col gap-2">
    <div class="flex items-baseline justify-between">
      <h2 class="text-[11px] font-semibold uppercase tracking-[0.08em] text-muted-foreground">
        Limpieza sugerida
      </h2>
      <span v-if="isReal" class="num text-xs text-safe">
        {{ formatBytes(scanStore.realSuggestionsTotalBytes) }}
      </span>
      <span v-else class="num text-xs text-safe">
        {{ formatGb(scanStore.suggestionsTotalGb) }}
      </span>
    </div>

    <!-- Sugerencias reales sobre el índice activo -->
    <template v-if="isReal">
      <div
        v-if="scanStore.suggestionsLoading"
        class="p-3.5 rounded-xl bg-card border border-border flex items-center gap-2 text-xs text-muted-foreground"
      >
        <Loader2 class="size-3.5 animate-spin shrink-0" />
        <span>Analizando sugerencias…</span>
      </div>

      <div
        v-else-if="scanStore.realSuggestions.length === 0"
        class="p-3.5 rounded-xl bg-card border border-border flex items-start gap-2.5 text-xs text-muted-foreground"
      >
        <Sparkles class="size-3.5 mt-0.5 text-safe shrink-0" :stroke-width="1.6" />
        <span>No se encontraron cachés, instaladores ni temporales sugeridos aquí.</span>
      </div>

      <div
        v-for="suggestion in scanStore.realSuggestions"
        v-else
        :key="suggestion.id"
        role="button"
        tabindex="0"
        class="w-full text-left flex gap-2.5 items-start p-3 rounded-xl border transition-colors duration-150 cursor-pointer"
        :class="
          isSuggestionSelected(suggestion)
            ? 'bg-surface-2 border-border-strong'
            : 'bg-card border-border hover:border-border-strong'
        "
        @click="handleInspectSuggestion(suggestion)"
        @keydown.enter.prevent="handleInspectSuggestion(suggestion)"
      >
        <span
          class="size-2.5 mt-1 rounded-[3px] shrink-0"
          :class="CATEGORY_META[categoryKeyFromIndex(suggestion.category)].bgClass"
        />
        <div class="flex-1 min-w-0 flex flex-col gap-0.5">
          <div class="flex justify-between gap-2 items-baseline">
            <span class="font-medium text-[13px] text-foreground truncate" :title="suggestion.title">
              {{ suggestion.title }}
            </span>
            <span class="num text-xs text-foreground shrink-0">
              {{ formatBytes(suggestion.totalBytes) }}
            </span>
          </div>
          <span class="text-xs text-muted-foreground">
            {{ suggestion.subtitle }}
          </span>

          <div class="mt-1.5 flex items-center">
            <button
              v-if="suggestion.canAddToBasket"
              type="button"
              class="inline-flex items-center gap-1 text-[11px] font-medium rounded-md px-2 py-1 transition-colors cursor-pointer"
              :class="
                basketStore.areSuggestionItemsInBasket(suggestion.items)
                  ? 'bg-safe-soft text-safe hover:opacity-85'
                  : 'bg-surface-2 text-primary hover:bg-primary/15'
              "
              @click.stop="handleToggleBasket(suggestion)"
            >
              <Check
                v-if="basketStore.areSuggestionItemsInBasket(suggestion.items)"
                class="size-3"
                :stroke-width="2"
              />
              <Plus v-else class="size-3" :stroke-width="2" />
              <span>
                {{
                  basketStore.areSuggestionItemsInBasket(suggestion.items)
                    ? "En la cesta"
                    : "Añadir a la cesta"
                }}
              </span>
            </button>

            <span v-else class="text-[11px] text-muted-foreground">
              Vaciar desde el escritorio
            </span>
          </div>
        </div>
      </div>
    </template>

    <!-- Sugerencias de ejemplo (antes del primer escaneo real) -->
    <template v-else>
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
    </template>
  </section>
</template>
