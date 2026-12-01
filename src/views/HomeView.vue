<script setup lang="ts">
import { useRouter } from "vue-router";
import { FolderOpen, HardDrive, ShieldCheck, Trash2, Zap } from "@lucide/vue";
import { useScanStore } from "@/stores/scan";
import { formatGbWhole } from "@/lib/format";

const router = useRouter();
const scanStore = useScanStore();

function scanDrive(driveId: string): void {
  scanStore.selectDrive(driveId);
  router.push("/scan");
}

function openLastScan(): void {
  router.push("/scan");
}

function chooseFolder(): void {
  router.push("/scan");
}

function usedPercent(used: number, total: number): number {
  if (total <= 0) return 0;
  return Math.min(100, Math.round((used / total) * 100));
}
</script>

<template>
  <main class="flex-1 w-full overflow-y-auto overflow-x-hidden flex flex-col">
    <div class="w-full max-w-[1040px] mx-auto my-auto px-6 py-10 flex flex-col gap-10">
      <header class="flex flex-col gap-2.5">
        <h1 class="font-display text-[36px] md:text-[40px] font-semibold leading-[1.1] tracking-[-0.03em]">
          ¿Qué quieres analizar?
        </h1>
        <p class="text-base text-muted-foreground max-w-[620px] leading-relaxed">
          Quadra lee tu disco en segundos y te enseña qué ocupa espacio. No borra nada hasta que tú lo confirmes.
        </p>
      </header>

      <section
        aria-label="Unidades disponibles"
        class="grid grid-cols-1 md:grid-cols-3 gap-4"
      >
        <article
          v-for="drive in scanStore.drives"
          :key="drive.id"
          class="p-5 rounded-2xl bg-card border flex flex-col gap-4 transition-colors duration-150"
          :class="drive.isSystem ? 'border-border-strong' : 'border-border hover:border-border-strong'"
        >
          <div class="flex items-center gap-3">
            <span
              class="size-11 rounded-xl flex items-center justify-center shrink-0"
              :class="
                drive.isSystem
                  ? 'bg-primary/15 text-primary'
                  : 'bg-surface-2 text-text-secondary'
              "
            >
              <HardDrive class="size-5" :stroke-width="1.5" />
            </span>
            <div class="flex flex-col gap-0.5 min-w-0">
              <span class="font-semibold text-base text-foreground truncate">
                {{ drive.label }}
              </span>
              <span class="text-xs text-muted-foreground">
                {{ drive.kind }} · {{ drive.fs }}{{ drive.isSystem ? " · sistema" : "" }}
              </span>
            </div>
          </div>

          <div class="flex flex-col gap-1.5">
            <div class="h-2 rounded-full bg-surface-2 overflow-hidden">
              <div
                class="h-full rounded-full transition-all duration-300"
                :class="drive.isSystem ? 'bg-primary' : 'bg-muted-foreground'"
                :style="{ width: `${usedPercent(drive.usedGb, drive.totalGb)}%` }"
              />
            </div>
            <div class="flex justify-between num text-xs text-muted-foreground">
              <span>{{ formatGbWhole(drive.usedGb) }} usados</span>
              <span>{{ formatGbWhole(drive.totalGb - drive.usedGb) }} libres</span>
            </div>
          </div>

          <button
            type="button"
            class="h-11 rounded-lg font-semibold text-sm flex items-center justify-center transition-colors duration-150 cursor-pointer mt-auto"
            :class="
              drive.isSystem
                ? 'bg-primary text-primary-foreground hover:opacity-90'
                : 'bg-surface-2 text-foreground border border-border-strong hover:bg-accent'
            "
            @click="scanDrive(drive.id)"
          >
            Escanear {{ drive.letter }}
          </button>
        </article>

        <article
          class="p-5 rounded-2xl bg-transparent border border-dashed border-border-strong flex flex-col gap-4 justify-between"
        >
          <div class="flex items-center gap-3">
            <span class="size-11 rounded-xl bg-surface-2 text-text-secondary flex items-center justify-center shrink-0">
              <FolderOpen class="size-5" :stroke-width="1.5" />
            </span>
            <div class="flex flex-col gap-0.5">
              <span class="font-semibold text-base text-foreground">Una carpeta concreta</span>
              <span class="text-xs text-muted-foreground">Analiza solo lo que necesites</span>
            </div>
          </div>

          <button
            type="button"
            class="h-11 rounded-lg bg-transparent text-foreground font-semibold text-sm border border-border-strong hover:bg-accent transition-colors duration-150 cursor-pointer"
            @click="chooseFolder"
          >
            Elegir carpeta…
          </button>
        </article>
      </section>

      <section class="flex flex-col gap-3">
        <h2 class="text-[11px] font-semibold uppercase tracking-[0.08em] text-muted-foreground">
          Última ruta escaneada
        </h2>
        <div class="border border-border rounded-xl overflow-hidden bg-card">
          <button
            type="button"
            class="w-full grid grid-cols-[minmax(0,1fr)_auto_auto] gap-4 items-center px-4 py-3.5 text-left hover:bg-surface-2 transition-colors duration-150 cursor-pointer"
            @click="openLastScan"
          >
            <span class="num text-[13px] text-foreground truncate">
              {{ scanStore.lastScannedPath }}
            </span>
            <span class="text-xs text-muted-foreground">hace un momento</span>
            <span class="num text-xs text-safe">476 GB analizados</span>
          </button>
        </div>
      </section>

      <div class="flex flex-wrap gap-6 text-[13px] text-text-secondary">
        <span class="inline-flex items-center gap-2">
          <ShieldCheck class="size-4 text-safe shrink-0" :stroke-width="1.5" />
          Solo lectura al escanear
        </span>
        <span class="inline-flex items-center gap-2">
          <Trash2 class="size-4 text-safe shrink-0" :stroke-width="1.5" />
          Borra a la papelera por defecto
        </span>
        <span class="inline-flex items-center gap-2">
          <Zap class="size-4 text-safe shrink-0" :stroke-width="1.5" />
          Escaneo en paralelo sin bloquear la interfaz
        </span>
      </div>
    </div>
  </main>
</template>
