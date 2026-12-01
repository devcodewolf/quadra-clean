<script setup lang="ts">
import { computed, ref } from "vue";
import { Check, Copy, ExternalLink, FolderOpen, Lock, Trash2 } from "@lucide/vue";
import SafetyBadge from "@/components/SafetyBadge.vue";
import { useScanStore } from "@/stores/scan";
import { useBasketStore } from "@/stores/basket";
import { CATEGORY_META } from "@/lib/colors";
import { formatCount, formatGb, formatPercent } from "@/lib/format";

const scanStore = useScanStore();
const basketStore = useBasketStore();

const copied = ref(false);

const item = computed(() => scanStore.selectedItem);
const inBasket = computed(() => basketStore.isInBasket(item.value.id));
const isProtected = computed(() => item.value.safety === "danger");

async function copyPath(): Promise<void> {
  try {
    await navigator.clipboard.writeText(item.value.path);
    copied.value = true;
    window.setTimeout(() => {
      copied.value = false;
    }, 1500);
  } catch {
    // Portapapeles no disponible
  }
}
</script>

<template>
  <aside
    aria-label="Detalles"
    class="w-full lg:w-[272px] xl:w-[300px] shrink-0 p-[18px] border-t lg:border-t-0 lg:border-l border-border bg-sidebar flex flex-col gap-[18px] overflow-y-auto overflow-x-hidden"
  >
    <div class="flex flex-col gap-1.5">
      <span class="inline-flex items-center gap-1.5 text-xs text-text-secondary">
        <span
          class="size-2.5 rounded-[3px] shrink-0"
          :class="CATEGORY_META[item.category].bgClass"
        />
        {{ item.categoryLabel }}
      </span>
      <h2 class="font-display text-2xl font-semibold leading-[30px] tracking-[-0.02em] text-foreground">
        {{ item.name }}
      </h2>
      <span class="num text-[11px] text-muted-foreground break-all">
        {{ item.path }}
      </span>
    </div>

    <div class="grid grid-cols-2 gap-2">
      <div class="px-3 py-2.5 rounded-lg bg-surface-2 flex flex-col gap-0.5">
        <span class="text-[11px] text-muted-foreground">Tamaño</span>
        <span class="num text-lg font-medium text-foreground">
          {{ formatGb(item.sizeGb) }}
        </span>
      </div>
      <div class="px-3 py-2.5 rounded-lg bg-surface-2 flex flex-col gap-0.5">
        <span class="text-[11px] text-muted-foreground">Del espacio usado</span>
        <span class="num text-lg font-medium text-foreground">
          {{ formatPercent(item.sizeGb, scanStore.activeDrive.usedGb) }}
        </span>
      </div>
      <div class="px-3 py-2.5 rounded-lg bg-surface-2 flex flex-col gap-0.5">
        <span class="text-[11px] text-muted-foreground">Archivos</span>
        <span class="num text-sm text-foreground">
          {{ formatCount(item.files) }}
        </span>
      </div>
      <div class="px-3 py-2.5 rounded-lg bg-surface-2 flex flex-col gap-0.5">
        <span class="text-[11px] text-muted-foreground">Último cambio</span>
        <span class="text-sm text-foreground truncate">{{ item.modified }}</span>
      </div>
    </div>

    <SafetyBadge
      variant="panel"
      :level="item.safety"
      :label="item.safetyLabel"
      :hint="item.hint"
    />

    <div class="flex flex-col gap-2.5">
      <h3 class="text-[11px] font-semibold uppercase tracking-[0.08em] text-muted-foreground">
        Qué ocupa más dentro
      </h3>
      <div v-for="part in item.parts" :key="part.name" class="flex flex-col gap-1">
        <div class="flex justify-between gap-2 text-xs">
          <span class="text-text-secondary truncate">{{ part.name }}</span>
          <span class="num text-muted-foreground shrink-0">{{ part.sizeLabel }}</span>
        </div>
        <div class="h-1.5 rounded-full bg-surface-2 overflow-hidden">
          <div
            class="h-full rounded-full"
            :class="CATEGORY_META[item.category].bgClass"
            :style="{ width: `${part.widthPercent}%` }"
          />
        </div>
      </div>
    </div>

    <div class="mt-auto pt-2 flex flex-col gap-2">
      <template v-if="isProtected">
        <button
          type="button"
          disabled
          class="h-11 rounded-lg border border-border bg-surface-2 text-muted-foreground text-[13px] flex items-center justify-center gap-2 cursor-not-allowed"
        >
          <Lock class="size-3.5" :stroke-width="1.5" />
          Protegido por el sistema
        </button>
      </template>

      <template v-else>
        <button
          v-if="item.steamAppId"
          type="button"
          class="h-11 rounded-lg bg-primary text-primary-foreground text-sm font-semibold flex items-center justify-center gap-2 hover:opacity-90 transition-opacity duration-150 cursor-pointer"
        >
          <ExternalLink class="size-4" :stroke-width="1.5" />
          Desinstalar en Steam
        </button>

        <button
          type="button"
          class="h-11 rounded-lg text-sm font-semibold flex items-center justify-center gap-2 transition-colors duration-150 cursor-pointer"
          :class="
            inBasket
              ? 'bg-surface-2 text-foreground border border-border-strong hover:bg-accent'
              : item.steamAppId
                ? 'bg-card text-foreground border border-border-strong hover:bg-accent'
                : 'bg-primary text-primary-foreground hover:opacity-90'
          "
          @click="basketStore.toggleItem(item.id)"
        >
          <Trash2 class="size-4" :stroke-width="1.5" />
          {{ inBasket ? "Quitar de la cesta" : "Añadir a la cesta de limpieza" }}
        </button>

        <button
          type="button"
          class="h-10 rounded-lg bg-transparent text-danger border border-danger/40 text-[13px] font-medium hover:bg-danger-soft transition-colors duration-150 cursor-pointer"
        >
          Enviar a la papelera ahora
        </button>
      </template>

      <div class="flex gap-2">
        <button
          type="button"
          class="flex-1 h-10 rounded-lg bg-surface-2 text-text-secondary border border-border text-xs font-medium inline-flex items-center justify-center gap-1.5 hover:bg-accent hover:text-foreground transition-colors duration-150 cursor-pointer"
        >
          <FolderOpen class="size-3.5" :stroke-width="1.5" />
          Explorador
        </button>
        <button
          type="button"
          class="flex-1 h-10 rounded-lg bg-surface-2 text-text-secondary border border-border text-xs font-medium inline-flex items-center justify-center gap-1.5 hover:bg-accent hover:text-foreground transition-colors duration-150 cursor-pointer"
          @click="copyPath"
        >
          <Check v-if="copied" class="size-3.5 text-safe" :stroke-width="1.8" />
          <Copy v-else class="size-3.5" :stroke-width="1.5" />
          {{ copied ? "¡Copiada!" : "Copiar ruta" }}
        </button>
      </div>
    </div>
  </aside>
</template>
