<script setup lang="ts">
import { onMounted } from "vue";
import { useRouter } from "vue-router";
import { open } from "@tauri-apps/plugin-dialog";
import { FolderOpen, HardDrive, RefreshCw, ShieldCheck, Trash2, Zap } from "@lucide/vue";
import { useScanStore } from "@/stores/scan";
import { formatBytes } from "@/lib/format";

const router = useRouter();
const scanStore = useScanStore();

onMounted(() => {
  void scanStore.loadDrives();
});

function scanDrive(letter: string): void {
  scanStore.selectDrive(letter);
  void scanStore.startScan();
  router.push("/scan");
}

function openLastScan(): void {
  if (!scanStore.lastScannedPath) return;
  router.push("/scan");
}

async function chooseFolder(): Promise<void> {
  if (typeof window === "undefined" || !("__TAURI_INTERNALS__" in window)) {
    router.push("/scan");
    return;
  }

  const selected = await open({
    directory: true,
    multiple: false,
    title: "Elegir carpeta para analizar",
  });

  if (typeof selected === "string" && selected.length > 0) {
    scanStore.selectCustomFolder(selected);
    void scanStore.startScan(selected);
    router.push("/scan");
  }
}

function usedPercent(used: number, total: number): number {
  if (total <= 0) return 0;
  return Math.min(100, Math.round((used / total) * 100));
}
</script>

<template>
  <main class="flex-1 w-full overflow-y-auto overflow-x-hidden flex flex-col">
    <div class="w-full max-w-[1040px] mx-auto my-auto px-6 py-10 flex flex-col gap-10">
      <header class="flex flex-wrap items-end justify-between gap-4">
        <div class="flex flex-col gap-2.5">
          <h1 class="font-display text-[36px] md:text-[40px] font-semibold leading-[1.1] tracking-[-0.03em]">
            ¿Qué quieres analizar?
          </h1>
          <p class="text-base text-muted-foreground max-w-[620px] leading-relaxed">
            QuadraClean lee tu disco en segundos y te enseña qué ocupa espacio. No borra nada hasta que tú lo confirmes.
          </p>
        </div>

        <button
          type="button"
          :disabled="scanStore.drivesLoading"
          class="h-9 px-3 rounded-lg bg-card text-text-secondary border border-border text-[13px] inline-flex items-center gap-1.5 hover:bg-accent hover:text-foreground transition-colors duration-150 cursor-pointer disabled:opacity-50"
          @click="scanStore.loadDrives()"
        >
          <RefreshCw
            class="size-3.5"
            :class="{ 'animate-spin': scanStore.drivesLoading }"
            :stroke-width="1.5"
          />
          Actualizar unidades
        </button>
      </header>

      <div
        v-if="scanStore.drivesError"
        class="p-4 rounded-xl bg-danger-soft border border-danger/30 text-sm text-danger"
      >
        {{ scanStore.drivesError }}
      </div>

      <section
        aria-label="Unidades disponibles"
        class="grid grid-cols-1 md:grid-cols-3 gap-4"
      >
        <article
          v-for="drive in scanStore.drives"
          :key="drive.mountPoint"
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
                {{ drive.label }} ({{ drive.letter }})
              </span>
              <span class="text-xs text-muted-foreground">
                {{ drive.kind }} · {{ drive.fileSystem }}{{ drive.isSystem ? " · sistema" : "" }}
              </span>
            </div>
          </div>

          <div class="flex flex-col gap-1.5">
            <div class="h-2 rounded-full bg-surface-2 overflow-hidden">
              <div
                class="h-full rounded-full transition-all duration-300"
                :class="drive.isSystem ? 'bg-primary' : 'bg-muted-foreground'"
                :style="{ width: `${usedPercent(drive.usedBytes, drive.totalBytes)}%` }"
              />
            </div>
            <div class="flex justify-between num text-xs text-muted-foreground">
              <span>{{ formatBytes(drive.usedBytes) }} usados</span>
              <span>{{ formatBytes(drive.availableBytes) }} libres</span>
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
            @click="scanDrive(drive.letter)"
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

      <section v-if="scanStore.lastScannedPath" class="flex flex-col gap-3">
        <h2 class="text-[11px] font-semibold uppercase tracking-[0.08em] text-muted-foreground">
          Última ruta seleccionada
        </h2>
        <div class="border border-border rounded-xl overflow-hidden bg-card">
          <button
            type="button"
            class="w-full grid grid-cols-[minmax(0,1fr)_auto] gap-4 items-center px-4 py-3.5 text-left hover:bg-surface-2 transition-colors duration-150 cursor-pointer"
            @click="openLastScan"
          >
            <span class="num text-[13px] text-foreground truncate">
              {{ scanStore.lastScannedPath }}
            </span>
            <span class="text-xs text-primary">Abrir vista</span>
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
