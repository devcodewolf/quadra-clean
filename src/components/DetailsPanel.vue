<script setup lang="ts">
import { computed, ref } from "vue";
import { Check, Copy, ExternalLink, FolderOpen, Lock, Trash2 } from "@lucide/vue";
import SafetyBadge from "@/components/SafetyBadge.vue";
import { commands } from "@/lib/bindings";
import { useScanStore } from "@/stores/scan";
import { useBasketStore } from "@/stores/basket";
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

const scanStore = useScanStore();
const basketStore = useBasketStore();

const copied = ref(false);

// Modo real (Fase 6+)
const real = computed(() => (scanStore.hasRealIndex ? scanStore.selectedDetails : null));
const realCategory = computed(() =>
  real.value ? CATEGORY_META[categoryKeyFromIndex(real.value.category)] : CATEGORY_META.other,
);
const realSafety = computed(() =>
  real.value ? safetyLevelFromIndex(real.value.safety) : "care",
);
const realInBasket = computed(() =>
  real.value ? basketStore.isRealNodeInBasket(real.value.id) : false,
);

// Modo ejemplo (antes del primer escaneo)
const mockItem = computed(() => scanStore.selectedItem);
const mockInBasket = computed(() => basketStore.isInBasket(mockItem.value.id));
const mockProtected = computed(() => mockItem.value.safety === "danger");

async function copyPath(path: string): Promise<void> {
  try {
    await navigator.clipboard.writeText(path);
    copied.value = true;
    window.setTimeout(() => {
      copied.value = false;
    }, 1500);
  } catch {
    // Portapapeles no disponible
  }
}

async function openInExplorer(nodeId: number): Promise<void> {
  try {
    await commands.revealInExplorer(nodeId);
  } catch {
    // Ignorar fuera de Windows/Tauri
  }
}

async function openSteam(appid: string): Promise<void> {
  try {
    await commands.openSteamUninstall(appid);
  } catch {
    // Ignorar si Steam no está instalado
  }
}

function handleTopChildClick(childId: number, isDir: boolean): void {
  if (isDir) {
    void scanStore.enterNode(childId);
    return;
  }
  scanStore.selectRealNodeById(childId);
}
</script>

<template>
  <!-- Panel real -->
  <aside
    v-if="real"
    aria-label="Detalles"
    class="w-full lg:w-[272px] xl:w-[300px] shrink-0 p-[18px] border-t lg:border-t-0 lg:border-l border-border bg-sidebar flex flex-col gap-[18px] overflow-y-auto overflow-x-hidden"
  >
    <div class="flex flex-col gap-1.5">
      <span class="inline-flex items-center gap-1.5 text-xs text-text-secondary">
        <span
          class="size-2.5 rounded-[3px] shrink-0"
          :class="realCategory.bgClass"
        />
        {{ realCategory.label }}
      </span>
      <h2
        class="font-display text-2xl font-semibold leading-[30px] tracking-[-0.02em] text-foreground break-words"
      >
        {{ real.name }}
      </h2>
      <span class="num text-[11px] text-muted-foreground break-all">
        {{ real.path }}
      </span>
    </div>

    <div class="grid grid-cols-2 gap-2">
      <div class="px-3 py-2.5 rounded-lg bg-surface-2 flex flex-col gap-0.5">
        <span class="text-[11px] text-muted-foreground">Tamaño</span>
        <span class="num text-lg font-medium text-foreground">
          {{ formatBytes(real.size) }}
        </span>
      </div>
      <div class="px-3 py-2.5 rounded-lg bg-surface-2 flex flex-col gap-0.5">
        <span class="text-[11px] text-muted-foreground">Del total</span>
        <span class="num text-lg font-medium text-foreground">
          {{ formatPercent(real.size, real.rootSize) }}
        </span>
      </div>
      <div class="px-3 py-2.5 rounded-lg bg-surface-2 flex flex-col gap-0.5">
        <span class="text-[11px] text-muted-foreground">Archivos</span>
        <span class="num text-sm text-foreground">
          {{ formatCount(real.files) }}
        </span>
      </div>
      <div class="px-3 py-2.5 rounded-lg bg-surface-2 flex flex-col gap-0.5">
        <span class="text-[11px] text-muted-foreground">Último cambio</span>
        <span class="text-sm text-foreground truncate">
          {{ formatEpochDate(real.modified) }}
        </span>
      </div>
    </div>

    <SafetyBadge
      variant="panel"
      :level="realSafety"
      :label="real.safetyLabel"
      :hint="real.safetyReason"
    />

    <div v-if="real.topChildren.length > 0" class="flex flex-col gap-2.5">
      <h3 class="text-[11px] font-semibold uppercase tracking-[0.08em] text-muted-foreground">
        Qué ocupa más dentro
      </h3>
      <button
        v-for="child in real.topChildren"
        :key="child.id"
        type="button"
        class="w-full text-left flex flex-col gap-1 rounded-md p-1 -m-1 hover:bg-surface-2 transition-colors duration-150 cursor-pointer"
        @click="handleTopChildClick(child.id, child.isDir)"
      >
        <div class="flex justify-between gap-2 text-xs">
          <span class="text-text-secondary truncate">{{ child.name }}</span>
          <span class="num text-muted-foreground shrink-0">
            {{ formatBytes(child.size) }}
          </span>
        </div>
        <div class="h-1.5 rounded-full bg-surface-2 overflow-hidden">
          <div
            class="h-full rounded-full"
            :class="realCategory.bgClass"
            :style="{
              width: `${real.size > 0 ? Math.max(2, Math.round((child.size / real.size) * 100)) : 0}%`,
            }"
          />
        </div>
      </button>
    </div>

    <div class="mt-auto pt-2 flex flex-col gap-2">
      <template v-if="realSafety === 'danger'">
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
          v-if="real.steamAppid"
          type="button"
          class="h-11 rounded-lg bg-primary text-primary-foreground text-sm font-semibold flex items-center justify-center gap-2 hover:opacity-90 transition-opacity duration-150 cursor-pointer"
          @click="openSteam(real.steamAppid)"
        >
          <ExternalLink class="size-4" :stroke-width="1.5" />
          Desinstalar en Steam
        </button>

        <button
          type="button"
          class="h-11 rounded-lg text-sm font-semibold flex items-center justify-center gap-2 transition-colors duration-150 cursor-pointer"
          :class="
            realInBasket
              ? 'bg-surface-2 text-foreground border border-border-strong hover:bg-accent'
              : real.steamAppid
                ? 'bg-card text-foreground border border-border-strong hover:bg-accent'
                : 'bg-primary text-primary-foreground hover:opacity-90'
          "
          @click="basketStore.toggleRealNode(real)"
        >
          <Trash2 class="size-4" :stroke-width="1.5" />
          {{ realInBasket ? "Quitar de la cesta" : "Añadir a la cesta de limpieza" }}
        </button>
      </template>

      <div class="flex gap-2">
        <button
          type="button"
          class="flex-1 h-10 rounded-lg bg-surface-2 text-text-secondary border border-border text-xs font-medium inline-flex items-center justify-center gap-1.5 hover:bg-accent hover:text-foreground transition-colors duration-150 cursor-pointer"
          @click="openInExplorer(real.id)"
        >
          <FolderOpen class="size-3.5" :stroke-width="1.5" />
          Explorador
        </button>
        <button
          type="button"
          class="flex-1 h-10 rounded-lg bg-surface-2 text-text-secondary border border-border text-xs font-medium inline-flex items-center justify-center gap-1.5 hover:bg-accent hover:text-foreground transition-colors duration-150 cursor-pointer"
          @click="copyPath(real.path)"
        >
          <Check v-if="copied" class="size-3.5 text-safe" :stroke-width="1.8" />
          <Copy v-else class="size-3.5" :stroke-width="1.5" />
          {{ copied ? "¡Copiada!" : "Copiar ruta" }}
        </button>
      </div>
    </div>
  </aside>

  <!-- Panel con datos de ejemplo antes del primer escaneo -->
  <aside
    v-else
    aria-label="Detalles"
    class="w-full lg:w-[272px] xl:w-[300px] shrink-0 p-[18px] border-t lg:border-t-0 lg:border-l border-border bg-sidebar flex flex-col gap-[18px] overflow-y-auto overflow-x-hidden"
  >
    <div class="flex flex-col gap-1.5">
      <span class="inline-flex items-center gap-1.5 text-xs text-text-secondary">
        <span
          class="size-2.5 rounded-[3px] shrink-0"
          :class="CATEGORY_META[mockItem.category].bgClass"
        />
        {{ mockItem.categoryLabel }}
      </span>
      <h2 class="font-display text-2xl font-semibold leading-[30px] tracking-[-0.02em] text-foreground">
        {{ mockItem.name }}
      </h2>
      <span class="num text-[11px] text-muted-foreground break-all">
        {{ mockItem.path }}
      </span>
    </div>

    <div class="grid grid-cols-2 gap-2">
      <div class="px-3 py-2.5 rounded-lg bg-surface-2 flex flex-col gap-0.5">
        <span class="text-[11px] text-muted-foreground">Tamaño</span>
        <span class="num text-lg font-medium text-foreground">
          {{ formatGb(mockItem.sizeGb) }}
        </span>
      </div>
      <div class="px-3 py-2.5 rounded-lg bg-surface-2 flex flex-col gap-0.5">
        <span class="text-[11px] text-muted-foreground">Del espacio usado</span>
        <span class="num text-lg font-medium text-foreground">
          {{ formatPercent(mockItem.sizeGb, scanStore.activeDriveUsedGb) }}
        </span>
      </div>
      <div class="px-3 py-2.5 rounded-lg bg-surface-2 flex flex-col gap-0.5">
        <span class="text-[11px] text-muted-foreground">Archivos</span>
        <span class="num text-sm text-foreground">
          {{ formatCount(mockItem.files) }}
        </span>
      </div>
      <div class="px-3 py-2.5 rounded-lg bg-surface-2 flex flex-col gap-0.5">
        <span class="text-[11px] text-muted-foreground">Último cambio</span>
        <span class="text-sm text-foreground truncate">{{ mockItem.modified }}</span>
      </div>
    </div>

    <SafetyBadge
      variant="panel"
      :level="mockItem.safety"
      :label="mockItem.safetyLabel"
      :hint="mockItem.hint"
    />

    <div class="flex flex-col gap-2.5">
      <h3 class="text-[11px] font-semibold uppercase tracking-[0.08em] text-muted-foreground">
        Qué ocupa más dentro
      </h3>
      <div v-for="part in mockItem.parts" :key="part.name" class="flex flex-col gap-1">
        <div class="flex justify-between gap-2 text-xs">
          <span class="text-text-secondary truncate">{{ part.name }}</span>
          <span class="num text-muted-foreground shrink-0">{{ part.sizeLabel }}</span>
        </div>
        <div class="h-1.5 rounded-full bg-surface-2 overflow-hidden">
          <div
            class="h-full rounded-full"
            :class="CATEGORY_META[mockItem.category].bgClass"
            :style="{ width: `${part.widthPercent}%` }"
          />
        </div>
      </div>
    </div>

    <div class="mt-auto pt-2 flex flex-col gap-2">
      <template v-if="mockProtected">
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
          v-if="mockItem.steamAppId"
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
            mockInBasket
              ? 'bg-surface-2 text-foreground border border-border-strong hover:bg-accent'
              : mockItem.steamAppId
                ? 'bg-card text-foreground border border-border-strong hover:bg-accent'
                : 'bg-primary text-primary-foreground hover:opacity-90'
          "
          @click="basketStore.toggleItem(mockItem.id)"
        >
          <Trash2 class="size-4" :stroke-width="1.5" />
          {{ mockInBasket ? "Quitar de la cesta" : "Añadir a la cesta de limpieza" }}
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
          @click="copyPath(mockItem.path)"
        >
          <Check v-if="copied" class="size-3.5 text-safe" :stroke-width="1.8" />
          <Copy v-else class="size-3.5" :stroke-width="1.5" />
          {{ copied ? "¡Copiada!" : "Copiar ruta" }}
        </button>
      </div>
    </div>
  </aside>
</template>
