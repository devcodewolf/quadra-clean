<script setup lang="ts">
import { computed, ref } from "vue";
import { RouterLink } from "vue-router";
import { AlertTriangle, ArrowLeft, CheckCircle2, Info, Loader2, Trash2 } from "@lucide/vue";
import { Checkbox } from "@/components/ui/checkbox";
import { RadioGroup, RadioGroupItem } from "@/components/ui/radio-group";
import {
  Dialog,
  DialogContent,
  DialogDescription,
  DialogFooter,
  DialogHeader,
  DialogTitle,
} from "@/components/ui/dialog";
import { Button } from "@/components/ui/button";
import { commands, type DeleteSummary } from "@/lib/bindings";
import { useBasketStore, type DeleteMode } from "@/stores/basket";
import { useScanStore } from "@/stores/scan";
import {
  CATEGORY_META,
  SAFETY_META,
  categoryKeyFromIndex,
  safetyLevelFromIndex,
} from "@/lib/colors";
import { formatBytes, formatGb, formatGbWhole } from "@/lib/format";

const basketStore = useBasketStore();
const scanStore = useScanStore();

const isReal = computed(() => scanStore.hasRealIndex);

// Estado de borrado real
const deleting = ref(false);
const permanentConfirmOpen = ref(false);
const mockPreviewOpen = ref(false);
const lastSummary = ref<DeleteSummary | null>(null);
const deleteError = ref<string | null>(null);

// Métricas en modo real (bytes)
const realUsedBefore = computed(() => scanStore.activeDrive.usedBytes);
const realTotal = computed(() => scanStore.activeDrive.totalBytes);
const realFreed = computed(() => basketStore.realTotalCheckedBytes);
const realUsedAfter = computed(() => Math.max(0, realUsedBefore.value - realFreed.value));
const realFreeAfter = computed(() => Math.min(realTotal.value, realTotal.value - realUsedAfter.value));

// Métricas en modo ejemplo (GB)
const mockUsedBeforeGb = computed(() => scanStore.activeDriveUsedGb);
const mockTotalGb = computed(() => scanStore.activeDriveTotalGb);
const mockFreedGb = computed(() => basketStore.totalCheckedGb);
const mockUsedAfterGb = computed(() => Math.max(0, mockUsedBeforeGb.value - mockFreedGb.value));
const mockFreeAfterGb = computed(() =>
  Math.min(mockTotalGb.value, mockTotalGb.value - mockUsedAfterGb.value),
);

const remainingPercent = computed(() => {
  if (isReal.value) {
    return realTotal.value > 0 ? (realUsedAfter.value / realTotal.value) * 100 : 0;
  }
  return mockTotalGb.value > 0 ? (mockUsedAfterGb.value / mockTotalGb.value) * 100 : 0;
});

const freedPercent = computed(() => {
  if (isReal.value) {
    return realTotal.value > 0 ? (realFreed.value / realTotal.value) * 100 : 0;
  }
  return mockTotalGb.value > 0 ? (mockFreedGb.value / mockTotalGb.value) * 100 : 0;
});

const activeCheckedCount = computed(() =>
  isReal.value ? basketStore.realCheckedCount : basketStore.checkedCount,
);

const freedLabel = computed(() =>
  isReal.value ? formatBytes(realFreed.value) : formatGb(mockFreedGb.value),
);

function handleMockCheck(id: string, value: boolean | "indeterminate"): void {
  basketStore.setChecked(id, value === true);
}

function handleRealCheck(nodeId: number, value: boolean | "indeterminate"): void {
  basketStore.setRealChecked(nodeId, value === true);
}

function handleModeChange(value: unknown): void {
  if (value === "trash" || value === "permanent") {
    basketStore.setDeleteMode(value as DeleteMode);
  }
}

async function executeRealDelete(): Promise<void> {
  const ids = basketStore.realCheckedItems.map((e) => e.nodeId);
  if (ids.length === 0) return;

  deleting.value = true;
  deleteError.value = null;
  lastSummary.value = null;

  try {
    const summary = await commands.deleteItems(ids, basketStore.deleteMode);
    lastSummary.value = summary;

    const deletedIds = summary.results.filter((r) => r.ok).map((r) => r.nodeId);
    if (deletedIds.length > 0) {
      basketStore.removeRealNodes(deletedIds);
      scanStore.applyDeletionSummary(summary.totalFreedBytes, deletedIds);
    }
  } catch (err) {
    deleteError.value = err instanceof Error ? err.message : String(err);
  } finally {
    deleting.value = false;
    permanentConfirmOpen.value = false;
  }
}

function handleCleanClick(): void {
  if (activeCheckedCount.value === 0 || deleting.value) return;

  if (!isReal.value) {
    mockPreviewOpen.value = true;
    return;
  }

  if (basketStore.deleteMode === "permanent") {
    permanentConfirmOpen.value = true;
    return;
  }

  void executeRealDelete();
}
</script>

<template>
  <main class="flex-1 overflow-y-auto overflow-x-hidden">
    <div class="w-full max-w-[1180px] mx-auto px-6 py-10 flex flex-col gap-7">
      <header class="flex flex-col gap-2">
        <RouterLink
          to="/scan"
          class="inline-flex items-center gap-1.5 text-[13px] text-primary hover:underline self-start"
        >
          <ArrowLeft class="size-3.5" :stroke-width="1.6" />
          Volver al mapa
        </RouterLink>
        <h1 class="font-display text-[32px] md:text-[34px] font-semibold leading-[1.1] tracking-[-0.03em]">
          Revisa antes de limpiar
        </h1>
        <p class="text-[15px] text-muted-foreground">
          Desmarca lo que quieras conservar. Nada se borra hasta que pulses el botón.
        </p>
      </header>

      <!-- Resumen tras ejecutar una limpieza real -->
      <section
        v-if="lastSummary"
        class="rounded-xl border p-4 flex flex-col gap-3"
        :class="
          lastSummary.failedCount > 0
            ? 'bg-care-soft border-care/40'
            : 'bg-safe-soft border-safe/40'
        "
      >
        <div class="flex items-center gap-2.5">
          <CheckCircle2
            v-if="lastSummary.failedCount === 0"
            class="size-5 text-safe shrink-0"
            :stroke-width="1.8"
          />
          <AlertTriangle
            v-else
            class="size-5 text-care shrink-0"
            :stroke-width="1.8"
          />
          <div class="flex flex-col">
            <span class="font-semibold text-sm text-foreground">
              Limpieza completada: {{ formatBytes(lastSummary.totalFreedBytes) }} liberados
              ({{ lastSummary.deletedCount }}
              {{ lastSummary.deletedCount === 1 ? "elemento" : "elementos" }})
            </span>
            <span v-if="lastSummary.failedCount > 0" class="text-xs text-text-secondary">
              {{ lastSummary.failedCount }}
              {{ lastSummary.failedCount === 1 ? "elemento omitido o bloqueado" : "elementos omitidos o bloqueados" }}.
            </span>
          </div>
        </div>

        <ul
          v-if="lastSummary.results.some((r) => !r.ok)"
          class="text-xs text-text-secondary space-y-1 pl-7 list-disc"
        >
          <li
            v-for="item in lastSummary.results.filter((r) => !r.ok)"
            :key="item.nodeId"
          >
            <span class="font-medium text-foreground">{{ item.name }}</span>:
            {{ item.error }}
          </li>
        </ul>
      </section>

      <div
        v-if="deleteError"
        class="p-4 rounded-xl bg-danger-soft border border-danger/40 text-sm text-danger"
      >
        {{ deleteError }}
      </div>

      <div class="flex flex-col lg:flex-row gap-5 items-start">
        <!-- Lista de elementos (modo real) -->
        <section v-if="isReal" class="flex-1 w-full min-w-0 flex flex-col gap-2.5">
          <div
            v-if="basketStore.realEntries.length === 0"
            class="p-8 rounded-2xl bg-card border border-border text-center flex flex-col items-center gap-3"
          >
            <Trash2 class="size-7 text-muted-foreground" :stroke-width="1.4" />
            <p class="font-medium text-sm text-foreground">Tu cesta está vacía</p>
            <p class="text-xs text-muted-foreground max-w-sm">
              Añade archivos o carpetas desde el panel de detalles o con clic derecho en el mapa y el árbol para revisarlos aquí antes de limpiar.
            </p>
            <RouterLink
              to="/scan"
              class="mt-1 inline-flex items-center h-9 px-4 rounded-lg bg-primary text-primary-foreground text-xs font-semibold hover:opacity-90"
            >
              Explorar disco
            </RouterLink>
          </div>

          <div
            v-for="entry in basketStore.realEntries"
            :key="entry.nodeId"
            class="grid grid-cols-[18px_12px_minmax(0,1fr)_auto] gap-3.5 items-center px-4 py-4 rounded-xl bg-card border border-border hover:border-border-strong transition-colors duration-150 cursor-pointer"
            @click="basketStore.setRealChecked(entry.nodeId, !entry.checked)"
          >
            <Checkbox
              :model-value="entry.checked"
              @click.stop
              @update:model-value="(val) => handleRealCheck(entry.nodeId, val)"
            />

            <span
              class="size-3 rounded-[3px] shrink-0"
              :class="CATEGORY_META[categoryKeyFromIndex(entry.category)].bgClass"
            />

            <div class="flex flex-col gap-0.5 min-w-0">
              <span class="font-semibold text-sm text-foreground truncate">
                {{ entry.name }}
              </span>
              <span class="num text-[11px] text-muted-foreground truncate">
                {{ entry.path }}
              </span>
              <span
                class="text-xs"
                :class="SAFETY_META[safetyLevelFromIndex(entry.safety)].textClass"
              >
                {{ entry.safety === 0 ? "Seguro" : "Revisa" }} · {{ entry.safetyReason }}
              </span>
            </div>

            <span
              class="num text-[15px] font-medium shrink-0"
              :class="entry.checked ? 'text-foreground' : 'text-muted-foreground'"
            >
              {{ formatBytes(entry.size) }}
            </span>
          </div>

          <div class="flex items-center gap-2.5 px-1 py-3 text-[13px] text-muted-foreground">
            <Info class="size-4 shrink-0" :stroke-width="1.5" />
            Los archivos del sistema están protegidos en el motor: nunca se borran desde aquí.
          </div>
        </section>

        <!-- Lista de elementos (modo ejemplo antes del primer escaneo) -->
        <section v-else class="flex-1 w-full min-w-0 flex flex-col gap-2.5">
          <div
            v-for="entry in basketStore.items"
            :key="entry.item.id"
            class="grid grid-cols-[18px_12px_minmax(0,1fr)_auto] gap-3.5 items-center px-4 py-4 rounded-xl bg-card border border-border hover:border-border-strong transition-colors duration-150 cursor-pointer"
            @click="basketStore.setChecked(entry.item.id, !entry.checked)"
          >
            <Checkbox
              :model-value="entry.checked"
              @click.stop
              @update:model-value="(val) => handleMockCheck(entry.item.id, val)"
            />

            <span
              class="size-3 rounded-[3px] shrink-0"
              :class="CATEGORY_META[entry.item.category].bgClass"
            />

            <div class="flex flex-col gap-0.5 min-w-0">
              <span class="font-semibold text-sm text-foreground">
                {{ entry.item.name }}
                <span v-if="entry.item.subtitle" class="font-normal text-muted-foreground">
                  · {{ entry.item.subtitle }}
                </span>
              </span>
              <span class="num text-[11px] text-muted-foreground truncate">
                {{ entry.item.path }}
              </span>
              <span
                class="text-xs"
                :class="SAFETY_META[entry.item.safety].textClass"
              >
                {{ entry.item.safety === "safe" ? "Seguro" : "Revisa" }} · {{ entry.item.hint }}
              </span>
            </div>

            <span
              class="num text-[15px] font-medium shrink-0"
              :class="entry.checked ? 'text-foreground' : 'text-muted-foreground'"
            >
              {{ formatGb(entry.item.sizeGb) }}
            </span>
          </div>

          <div class="flex items-center gap-2.5 px-1 py-3 text-[13px] text-muted-foreground">
            <Info class="size-4 shrink-0" :stroke-width="1.5" />
            Los archivos del sistema y los juegos de Steam nunca aparecen aquí: se gestionan desde Windows o Steam.
          </div>
        </section>

        <!-- Barra lateral de resumen -->
        <aside
          class="w-full lg:w-[340px] shrink-0 p-[22px] rounded-2xl bg-card border border-border-strong flex flex-col gap-5"
        >
          <div class="flex flex-col gap-1">
            <span class="text-[13px] text-muted-foreground">Vas a liberar</span>
            <span class="font-display text-[42px] font-semibold leading-[1.05] tracking-[-0.03em] text-safe num">
              {{ freedLabel }}
            </span>
          </div>

          <div class="flex flex-col gap-2">
            <div class="flex gap-0.5 h-2.5 rounded-md overflow-hidden bg-surface-2">
              <div
                class="h-full bg-primary transition-all duration-300"
                :style="{ width: `${remainingPercent}%` }"
              />
              <div
                class="h-full bg-safe transition-all duration-300"
                :style="{ width: `${freedPercent}%` }"
              />
            </div>
            <div class="flex justify-between num text-xs text-muted-foreground">
              <span v-if="isReal">
                {{ formatBytes(realUsedBefore) }} → {{ formatBytes(realUsedAfter) }} usados
              </span>
              <span v-else>
                {{ formatGbWhole(mockUsedBeforeGb) }} → {{ formatGbWhole(mockUsedAfterGb) }} usados
              </span>

              <span v-if="isReal">{{ formatBytes(realFreeAfter) }} libres</span>
              <span v-else>{{ formatGbWhole(mockFreeAfterGb) }} libres</span>
            </div>
          </div>

          <fieldset class="flex flex-col gap-2.5">
            <legend class="text-[11px] font-semibold uppercase tracking-[0.08em] text-muted-foreground mb-2.5">
              Cómo borrar
            </legend>

            <RadioGroup
              :model-value="basketStore.deleteMode"
              class="flex flex-col gap-2.5"
              @update:model-value="handleModeChange"
            >
              <label
                for="mode-trash"
                class="flex gap-3 items-start p-3 rounded-lg border cursor-pointer transition-colors duration-150"
                :class="
                  basketStore.deleteMode === 'trash'
                    ? 'bg-primary/10 border-primary/50'
                    : 'bg-surface-2 border-border hover:border-border-strong'
                "
              >
                <RadioGroupItem id="mode-trash" value="trash" class="mt-0.5" />
                <span class="flex flex-col gap-0.5">
                  <span class="font-semibold text-sm text-foreground">Enviar a la papelera</span>
                  <span class="text-xs text-text-secondary">Recomendado. Puedes recuperarlo.</span>
                </span>
              </label>

              <label
                for="mode-permanent"
                class="flex gap-3 items-start p-3 rounded-lg border cursor-pointer transition-colors duration-150"
                :class="
                  basketStore.deleteMode === 'permanent'
                    ? 'bg-danger-soft border-danger/50'
                    : 'bg-surface-2 border-border hover:border-border-strong'
                "
              >
                <RadioGroupItem id="mode-permanent" value="permanent" class="mt-0.5" />
                <span class="flex flex-col gap-0.5">
                  <span class="font-semibold text-sm text-foreground">Borrar definitivamente</span>
                  <span class="text-xs text-danger">No se puede deshacer.</span>
                </span>
              </label>
            </RadioGroup>
          </fieldset>

          <button
            type="button"
            :disabled="activeCheckedCount === 0 || deleting"
            class="h-12 rounded-xl font-semibold text-[15px] inline-flex items-center justify-center gap-2 transition-opacity duration-150 cursor-pointer disabled:opacity-40 disabled:cursor-not-allowed"
            :class="
              basketStore.deleteMode === 'permanent'
                ? 'bg-danger text-primary-foreground hover:opacity-90'
                : 'bg-primary text-primary-foreground hover:opacity-90'
            "
            @click="handleCleanClick"
          >
            <Loader2 v-if="deleting" class="size-4 animate-spin" />
            <span>
              {{
                deleting
                  ? "Limpiando…"
                  : basketStore.deleteMode === "permanent"
                    ? `Borrar definitivamente (${freedLabel})`
                    : `Enviar a la papelera (${freedLabel})`
              }}
            </span>
          </button>

          <RouterLink
            to="/scan"
            class="text-center text-[13px] text-primary hover:underline"
          >
            Seguir revisando
          </RouterLink>
        </aside>
      </div>
    </div>

    <!-- Confirmación extra obligatoria para borrado definitivo -->
    <Dialog v-model:open="permanentConfirmOpen">
      <DialogContent class="sm:max-w-md">
        <DialogHeader>
          <DialogTitle class="flex items-center gap-2 text-danger">
            <AlertTriangle class="size-5 shrink-0" />
            Confirmar borrado definitivo
          </DialogTitle>
          <DialogDescription>
            Vas a borrar de forma permanente
            <strong>{{ basketStore.realCheckedCount }}</strong>
            {{ basketStore.realCheckedCount === 1 ? "elemento" : "elementos" }}
            (<strong>{{ formatBytes(realFreed) }}</strong>). No pasarán por la Papelera de reciclaje y
            <strong>no se podrán recuperar</strong>.
          </DialogDescription>
        </DialogHeader>
        <DialogFooter class="gap-2">
          <Button variant="outline" :disabled="deleting" @click="permanentConfirmOpen = false">
            Cancelar
          </Button>
          <Button
            variant="destructive"
            :disabled="deleting"
            @click="executeRealDelete"
          >
            <Loader2 v-if="deleting" class="size-4 animate-spin mr-1.5" />
            Sí, borrar definitivamente
          </Button>
        </DialogFooter>
      </DialogContent>
    </Dialog>

    <!-- Diálogo de vista previa (solo si todavía no se ha escaneado ningún disco real) -->
    <Dialog v-model:open="mockPreviewOpen">
      <DialogContent class="sm:max-w-md">
        <DialogHeader>
          <DialogTitle>Datos de ejemplo</DialogTitle>
          <DialogDescription>
            Todavía no has escaneado ninguna unidad o carpeta real. Escanea primero una carpeta de pruebas o un disco para limpiar archivos reales.
          </DialogDescription>
        </DialogHeader>
        <DialogFooter>
          <Button @click="mockPreviewOpen = false">Entendido</Button>
        </DialogFooter>
      </DialogContent>
    </Dialog>
  </main>
</template>
