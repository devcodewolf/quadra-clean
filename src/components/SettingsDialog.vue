<script setup lang="ts">
import { open } from "@tauri-apps/plugin-dialog";
import { FolderPlus, Monitor, Moon, Sun, X } from "@lucide/vue";
import {
  Dialog,
  DialogContent,
  DialogDescription,
  DialogHeader,
  DialogTitle,
} from "@/components/ui/dialog";
import { RadioGroup, RadioGroupItem } from "@/components/ui/radio-group";
import { Button } from "@/components/ui/button";
import { useSettingsStore } from "@/stores/settings";
import { useUiStore, type ThemePreference } from "@/stores/ui";
import type { DeleteMode } from "@/stores/basket";

const settingsStore = useSettingsStore();
const uiStore = useUiStore();

const themeOptions: Array<{ id: ThemePreference; label: string }> = [
  { id: "system", label: "Sistema" },
  { id: "dark", label: "Oscuro" },
  { id: "light", label: "Crema" },
];

function handleModeChange(value: unknown): void {
  if (value === "trash" || value === "permanent") {
    settingsStore.setDefaultDeleteMode(value as DeleteMode);
  }
}

async function handlePickExcludedFolder(): Promise<void> {
  if (typeof window === "undefined" || !("__TAURI_INTERNALS__" in window)) return;
  try {
    const selected = await open({
      directory: true,
      multiple: false,
      title: "Elegir carpeta a excluir del escaneo",
    });
    if (typeof selected === "string" && selected.trim().length > 0) {
      settingsStore.addExcludedPath(selected);
    }
  } catch {
    // Cancelado por el usuario
  }
}
</script>

<template>
  <Dialog v-model:open="settingsStore.settingsOpen">
    <DialogContent class="sm:max-w-[500px] max-h-[85vh] overflow-y-auto">
      <DialogHeader>
        <DialogTitle class="font-display text-lg">Ajustes de QuadraClean</DialogTitle>
        <DialogDescription>
          Tus preferencias se guardan automáticamente en este equipo.
        </DialogDescription>
      </DialogHeader>

      <div class="flex flex-col gap-5 py-2">
        <!-- Tema -->
        <section class="flex flex-col gap-2">
          <h3 class="text-xs font-semibold uppercase tracking-[0.08em] text-muted-foreground">
            Aspecto
          </h3>
          <div class="grid grid-cols-3 gap-2">
            <button
              v-for="opt in themeOptions"
              :key="opt.id"
              type="button"
              class="h-10 rounded-lg border text-xs font-medium inline-flex items-center justify-center gap-1.5 transition-colors cursor-pointer"
              :class="
                uiStore.theme === opt.id
                  ? 'bg-primary/15 border-primary text-primary'
                  : 'bg-surface-2 border-border text-text-secondary hover:text-foreground hover:border-border-strong'
              "
              @click="settingsStore.setTheme(opt.id)"
            >
              <Monitor v-if="opt.id === 'system'" class="size-3.5" :stroke-width="1.6" />
              <Moon v-else-if="opt.id === 'dark'" class="size-3.5" :stroke-width="1.6" />
              <Sun v-else class="size-3.5" :stroke-width="1.6" />
              <span>{{ opt.label }}</span>
            </button>
          </div>
        </section>

        <!-- Modo de borrado por defecto -->
        <section class="flex flex-col gap-2">
          <h3 class="text-xs font-semibold uppercase tracking-[0.08em] text-muted-foreground">
            Modo de borrado por defecto
          </h3>
          <RadioGroup
            :model-value="settingsStore.defaultDeleteMode"
            class="flex flex-col gap-2"
            @update:model-value="handleModeChange"
          >
            <label
              for="settings-mode-trash"
              class="flex items-start gap-2.5 p-3 rounded-lg border cursor-pointer transition-colors"
              :class="
                settingsStore.defaultDeleteMode === 'trash'
                  ? 'bg-primary/10 border-primary/50'
                  : 'bg-surface-2 border-border hover:border-border-strong'
              "
            >
              <RadioGroupItem id="settings-mode-trash" value="trash" class="mt-0.5" />
              <span class="flex flex-col gap-0.5">
                <span class="text-sm font-medium text-foreground">Enviar a la papelera</span>
                <span class="text-xs text-muted-foreground">
                  Recomendado. Siempre podrás recuperar los archivos desde Windows.
                </span>
              </span>
            </label>

            <label
              for="settings-mode-permanent"
              class="flex items-start gap-2.5 p-3 rounded-lg border cursor-pointer transition-colors"
              :class="
                settingsStore.defaultDeleteMode === 'permanent'
                  ? 'bg-danger-soft border-danger/50'
                  : 'bg-surface-2 border-border hover:border-border-strong'
              "
            >
              <RadioGroupItem id="settings-mode-permanent" value="permanent" class="mt-0.5" />
              <span class="flex flex-col gap-0.5">
                <span class="text-sm font-medium text-foreground">Borrar definitivamente</span>
                <span class="text-xs text-danger">
                  Pide una confirmación adicional antes de borrar. No se puede deshacer.
                </span>
              </span>
            </label>
          </RadioGroup>
        </section>

        <!-- Rutas excluidas del escaneo -->
        <section class="flex flex-col gap-2">
          <div class="flex items-center justify-between gap-2">
            <h3 class="text-xs font-semibold uppercase tracking-[0.08em] text-muted-foreground">
              Carpetas excluidas del escaneo
            </h3>
            <Button
              variant="outline"
              size="sm"
              class="h-7 text-xs gap-1.5"
              @click="handlePickExcludedFolder"
            >
              <FolderPlus class="size-3.5" :stroke-width="1.6" />
              Añadir carpeta…
            </Button>
          </div>

          <p
            v-if="settingsStore.excludedPaths.length === 0"
            class="text-xs text-muted-foreground bg-surface-2 border border-border rounded-lg px-3 py-2.5"
          >
            No hay carpetas excluidas. Las que añadas aquí se omitirán en los próximos escaneos.
          </p>

          <ul v-else class="flex flex-col gap-1.5 max-h-36 overflow-y-auto">
            <li
              v-for="path in settingsStore.excludedPaths"
              :key="path"
              class="flex items-center justify-between gap-2 px-3 py-2 rounded-lg bg-surface-2 border border-border text-xs"
            >
              <span class="num truncate text-foreground" :title="path">{{ path }}</span>
              <button
                type="button"
                class="p-1 rounded text-muted-foreground hover:text-danger hover:bg-surface-1 transition-colors cursor-pointer shrink-0"
                title="Quitar exclusión"
                @click="settingsStore.removeExcludedPath(path)"
              >
                <X class="size-3.5" />
              </button>
            </li>
          </ul>
        </section>

        <!-- Atajos de teclado -->
        <section class="flex flex-col gap-1.5 pt-2 border-t border-border">
          <h3 class="text-xs font-semibold uppercase tracking-[0.08em] text-muted-foreground">
            Atajos de teclado
          </h3>
          <div class="grid grid-cols-2 gap-x-4 gap-y-1.5 text-xs text-muted-foreground">
            <div class="flex items-center justify-between">
              <span>Buscar</span>
              <kbd class="num px-1.5 py-0.5 rounded bg-surface-2 border border-border text-foreground">Ctrl+K</kbd>
            </div>
            <div class="flex items-center justify-between">
              <span>Añadir a la cesta</span>
              <kbd class="num px-1.5 py-0.5 rounded bg-surface-2 border border-border text-foreground">Supr</kbd>
            </div>
            <div class="flex items-center justify-between">
              <span>Atrás / Adelante</span>
              <kbd class="num px-1.5 py-0.5 rounded bg-surface-2 border border-border text-foreground">Alt+← / →</kbd>
            </div>
            <div class="flex items-center justify-between">
              <span>Subir carpeta</span>
              <kbd class="num px-1.5 py-0.5 rounded bg-surface-2 border border-border text-foreground">Retroceso</kbd>
            </div>
          </div>
        </section>
      </div>
    </DialogContent>
  </Dialog>
</template>
