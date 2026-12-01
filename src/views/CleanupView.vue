<script setup lang="ts">
import { computed, ref } from "vue";
import { RouterLink } from "vue-router";
import { ArrowLeft, Info } from "@lucide/vue";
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
import { useBasketStore, type DeleteMode } from "@/stores/basket";
import { useScanStore } from "@/stores/scan";
import { CATEGORY_META, SAFETY_META } from "@/lib/colors";
import { formatGb, formatGbWhole } from "@/lib/format";

const basketStore = useBasketStore();
const scanStore = useScanStore();

const confirmOpen = ref(false);

const usedBeforeGb = computed(() => scanStore.activeDrive.usedGb);
const totalGb = computed(() => scanStore.activeDrive.totalGb);
const freedGb = computed(() => basketStore.totalCheckedGb);
const usedAfterGb = computed(() => Math.max(0, usedBeforeGb.value - freedGb.value));
const freeAfterGb = computed(() => Math.min(totalGb.value, totalGb.value - usedAfterGb.value));

const remainingPercent = computed(() => {
  if (totalGb.value <= 0) return 0;
  return (usedAfterGb.value / totalGb.value) * 100;
});

const freedPercent = computed(() => {
  if (totalGb.value <= 0) return 0;
  return (freedGb.value / totalGb.value) * 100;
});

function handleCheckChange(id: string, value: boolean | "indeterminate"): void {
  basketStore.setChecked(id, value === true);
}

function handleModeChange(value: unknown): void {
  if (value === "trash" || value === "permanent") {
    basketStore.setDeleteMode(value as DeleteMode);
  }
}
</script>

<template>
  <main class="flex-1 overflow-y-auto">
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

      <div class="flex flex-col lg:flex-row gap-5 items-start">
        <!-- Items list -->
        <section class="flex-1 w-full min-w-0 flex flex-col gap-2.5">
          <div
            v-for="entry in basketStore.items"
            :key="entry.item.id"
            class="grid grid-cols-[18px_12px_minmax(0,1fr)_auto] gap-3.5 items-center px-4 py-4 rounded-xl bg-card border border-border hover:border-border-strong transition-colors duration-150 cursor-pointer"
            @click="basketStore.setChecked(entry.item.id, !entry.checked)"
          >
            <Checkbox
              :model-value="entry.checked"
              @click.stop
              @update:model-value="(val) => handleCheckChange(entry.item.id, val)"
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

        <!-- Summary sidebar -->
        <aside
          class="w-full lg:w-[340px] shrink-0 p-[22px] rounded-2xl bg-card border border-border-strong flex flex-col gap-5"
        >
          <div class="flex flex-col gap-1">
            <span class="text-[13px] text-muted-foreground">Vas a liberar</span>
            <span class="font-display text-[42px] font-semibold leading-[1.05] tracking-[-0.03em] text-safe num">
              {{ formatGb(freedGb) }}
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
              <span>{{ formatGbWhole(usedBeforeGb) }} → {{ formatGbWhole(usedAfterGb) }} usados</span>
              <span>{{ formatGbWhole(freeAfterGb) }} libres</span>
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
            :disabled="basketStore.checkedCount === 0"
            class="h-12 rounded-xl font-semibold text-[15px] transition-opacity duration-150 cursor-pointer disabled:opacity-40 disabled:cursor-not-allowed"
            :class="
              basketStore.deleteMode === 'permanent'
                ? 'bg-danger text-primary-foreground hover:opacity-90'
                : 'bg-primary text-primary-foreground hover:opacity-90'
            "
            @click="confirmOpen = true"
          >
            Limpiar {{ formatGb(freedGb) }}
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

    <!-- Mock preview dialog (Phase 1 only, never deletes anything) -->
    <Dialog v-model:open="confirmOpen">
      <DialogContent class="sm:max-w-md">
        <DialogHeader>
          <DialogTitle>Vista previa de limpieza (Fase 1)</DialogTitle>
          <DialogDescription>
            Todavía estamos con datos de ejemplo: no se ha borrado ningún archivo real. En la Fase 8 esta acción enviará los {{ basketStore.checkedCount }} elementos seleccionados ({{ formatGb(freedGb) }})
            {{ basketStore.deleteMode === "trash" ? "a la papelera de reciclaje" : "al borrado definitivo tras validación en Rust" }}.
          </DialogDescription>
        </DialogHeader>
        <DialogFooter>
          <Button @click="confirmOpen = false">Entendido</Button>
        </DialogFooter>
      </DialogContent>
    </Dialog>
  </main>
</template>
