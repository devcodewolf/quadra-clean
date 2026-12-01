<script setup lang="ts">
import { computed } from "vue";
import { RouterLink } from "vue-router";
import { AlertTriangle, Loader2, RefreshCw, X } from "@lucide/vue";
import { Progress } from "@/components/ui/progress";
import { useScanStore } from "@/stores/scan";
import { formatBytes, formatCount, formatDuration } from "@/lib/format";

const scanStore = useScanStore();

const isScanningDriveRoot = computed(() => {
  const target = scanStore.targetPath.replace(/\\+$/, "").toUpperCase();
  return target === scanStore.activeDrive.letter.toUpperCase();
});

const estimatedPercent = computed(() => {
  if (!scanStore.scanProgress || !isScanningDriveRoot.value) return null;
  const used = scanStore.activeDrive.usedBytes;
  if (used <= 0) return null;
  return Math.min(99, Math.round((scanStore.scanProgress.bytes / used) * 100));
});
</script>

<template>
  <div class="flex-1 flex items-center justify-center p-6">
    <!-- Escaneando -->
    <section
      v-if="scanStore.scanStatus === 'scanning'"
      class="w-full max-w-xl rounded-2xl border border-border-strong bg-card p-6 flex flex-col gap-5"
    >
      <div class="flex items-start justify-between gap-4">
        <div class="flex items-center gap-3 min-w-0">
          <span class="size-10 rounded-xl bg-primary/15 text-primary flex items-center justify-center shrink-0">
            <Loader2 class="size-5 animate-spin" :stroke-width="1.8" />
          </span>
          <div class="flex flex-col gap-0.5 min-w-0">
            <h2 class="font-display text-xl font-semibold text-foreground">
              Escaneando {{ scanStore.targetPath }}
            </h2>
            <span class="text-xs text-muted-foreground">
              Solo lectura · en paralelo sin bloquear la interfaz
            </span>
          </div>
        </div>

        <button
          type="button"
          class="h-9 px-3 rounded-lg border border-danger/40 text-danger text-[13px] font-medium inline-flex items-center gap-1.5 hover:bg-danger-soft transition-colors duration-150 cursor-pointer shrink-0"
          @click="scanStore.cancelScan()"
        >
          <X class="size-3.5" :stroke-width="1.8" />
          Cancelar
        </button>
      </div>

      <div class="flex flex-col gap-2">
        <Progress
          v-if="estimatedPercent !== null"
          :model-value="estimatedPercent"
          class="h-2"
        />
        <div
          v-else
          class="h-2 rounded-full bg-surface-2 overflow-hidden"
        >
          <div class="h-full w-1/3 rounded-full bg-primary animate-pulse" />
        </div>

        <div class="flex justify-between num text-xs text-muted-foreground">
          <span>
            {{ estimatedPercent !== null ? `~${estimatedPercent} % estimado` : "Recorriendo carpetas…" }}
          </span>
          <span>{{ formatDuration(scanStore.scanProgress?.elapsedMs ?? 0) }}</span>
        </div>
      </div>

      <div class="grid grid-cols-3 gap-2.5">
        <div class="px-3 py-2.5 rounded-lg bg-surface-2 flex flex-col gap-0.5">
          <span class="text-[11px] text-muted-foreground">Archivos</span>
          <span class="num text-base font-medium text-foreground">
            {{ formatCount(scanStore.scanProgress?.files ?? 0) }}
          </span>
        </div>
        <div class="px-3 py-2.5 rounded-lg bg-surface-2 flex flex-col gap-0.5">
          <span class="text-[11px] text-muted-foreground">Carpetas</span>
          <span class="num text-base font-medium text-foreground">
            {{ formatCount(scanStore.scanProgress?.dirs ?? 0) }}
          </span>
        </div>
        <div class="px-3 py-2.5 rounded-lg bg-surface-2 flex flex-col gap-0.5">
          <span class="text-[11px] text-muted-foreground">Espacio leído</span>
          <span class="num text-base font-medium text-foreground">
            {{ formatBytes(scanStore.scanProgress?.bytes ?? 0) }}
          </span>
        </div>
      </div>

      <div class="flex flex-col gap-1">
        <span class="text-[11px] uppercase tracking-[0.08em] font-semibold text-muted-foreground">
          Ruta actual
        </span>
        <p class="num text-xs text-text-secondary truncate">
          {{ scanStore.scanProgress?.currentPath ?? scanStore.targetPath }}
        </p>
        <p
          v-if="(scanStore.scanProgress?.inaccessibleFolders ?? 0) > 0"
          class="text-xs text-care"
        >
          {{ formatCount(scanStore.scanProgress?.inaccessibleFolders ?? 0) }} carpetas sin permiso de lectura (omitidas)
        </p>
      </div>
    </section>

    <!-- Cancelado o Error -->
    <section
      v-else-if="scanStore.scanStatus === 'cancelled' || scanStore.scanStatus === 'error'"
      class="w-full max-w-md rounded-2xl border border-border-strong bg-card p-6 flex flex-col gap-4"
    >
      <div class="flex items-center gap-3">
        <span
          class="size-10 rounded-xl flex items-center justify-center shrink-0"
          :class="
            scanStore.scanStatus === 'error'
              ? 'bg-danger-soft text-danger'
              : 'bg-care-soft text-care'
          "
        >
          <AlertTriangle class="size-5" :stroke-width="1.6" />
        </span>
        <div class="flex flex-col gap-0.5">
          <h2 class="font-display text-xl font-semibold text-foreground">
            {{ scanStore.scanStatus === "error" ? "No se pudo completar el escaneo" : "Escaneo cancelado" }}
          </h2>
          <p class="text-xs text-muted-foreground">
            {{ scanStore.scanError ?? "Se detuvo antes de terminar de indexar la ruta." }}
          </p>
        </div>
      </div>

      <div class="flex gap-2.5 pt-1">
        <button
          type="button"
          class="flex-1 h-10 rounded-lg bg-primary text-primary-foreground text-sm font-semibold inline-flex items-center justify-center gap-1.5 hover:opacity-90 transition-opacity duration-150 cursor-pointer"
          @click="scanStore.startScan()"
        >
          <RefreshCw class="size-4" :stroke-width="1.5" />
          Volver a escanear
        </button>
        <RouterLink
          to="/"
          class="flex-1 h-10 rounded-lg bg-surface-2 text-foreground border border-border-strong text-sm font-medium inline-flex items-center justify-center hover:bg-accent transition-colors duration-150"
        >
          Elegir otra ruta
        </RouterLink>
      </div>
    </section>
  </div>
</template>
