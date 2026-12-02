<script setup lang="ts">
import { onMounted, onUnmounted, ref } from "vue";
import { getCurrentWindow } from "@tauri-apps/api/window";
import { Copy, Minus, Square, X } from "@lucide/vue";

const isMaximized = ref(false);
let unlistenResize: (() => void) | null = null;

function isTauriEnv(): boolean {
  return typeof window !== "undefined" && "__TAURI_INTERNALS__" in window;
}

async function syncMaximizedState(): Promise<void> {
  if (!isTauriEnv()) return;
  try {
    isMaximized.value = await getCurrentWindow().isMaximized();
  } catch {
    // Ignorar fuera de Tauri
  }
}

async function handleMinimize(): Promise<void> {
  if (!isTauriEnv()) return;
  await getCurrentWindow().minimize();
}

async function handleToggleMaximize(): Promise<void> {
  if (!isTauriEnv()) return;
  const appWindow = getCurrentWindow();
  await appWindow.toggleMaximize();
  isMaximized.value = await appWindow.isMaximized();
}

async function handleClose(): Promise<void> {
  if (!isTauriEnv()) return;
  await getCurrentWindow().close();
}

onMounted(async () => {
  if (!isTauriEnv()) return;
  const appWindow = getCurrentWindow();
  await syncMaximizedState();
  unlistenResize = await appWindow.onResized(async () => {
    await syncMaximizedState();
  });
});

onUnmounted(() => {
  unlistenResize?.();
});
</script>

<template>
  <header
    data-tauri-drag-region
    class="h-11 shrink-0 flex items-center pl-4 border-b border-border bg-titlebar select-none"
  >
    <div
      data-tauri-drag-region
      class="flex items-center gap-2.5 pointer-events-none"
    >
      <svg width="20" height="20" viewBox="0 0 20 20" aria-hidden="true">
        <rect x="1" y="1" width="11" height="18" rx="2.5" class="fill-primary" />
        <rect x="13.5" y="1" width="5.5" height="9" rx="2" class="fill-cat-games" />
        <rect x="13.5" y="11.5" width="5.5" height="7.5" rx="2" class="fill-cat-video" />
      </svg>
      <span class="font-display font-semibold text-[15px] tracking-[-0.01em] text-foreground">
        QuadraClean
      </span>
    </div>

    <div data-tauri-drag-region class="flex-1 h-full" />

    <div class="flex items-center h-full">
      <slot name="actions" />

      <button
        type="button"
        aria-label="Minimizar"
        class="w-[46px] h-11 inline-flex items-center justify-center text-text-secondary hover:bg-accent hover:text-foreground transition-colors duration-150 cursor-pointer"
        @click="handleMinimize"
      >
        <Minus class="size-3.5" :stroke-width="1.5" />
      </button>

      <button
        type="button"
        :aria-label="isMaximized ? 'Restaurar' : 'Maximizar'"
        class="w-[46px] h-11 inline-flex items-center justify-center text-text-secondary hover:bg-accent hover:text-foreground transition-colors duration-150 cursor-pointer"
        @click="handleToggleMaximize"
      >
        <Copy v-if="isMaximized" class="size-3.5" :stroke-width="1.5" />
        <Square v-else class="size-3" :stroke-width="1.5" />
      </button>

      <button
        type="button"
        aria-label="Cerrar"
        class="w-[46px] h-11 inline-flex items-center justify-center text-text-secondary hover:bg-danger hover:text-primary-foreground transition-colors duration-150 cursor-pointer"
        @click="handleClose"
      >
        <X class="size-4" :stroke-width="1.5" />
      </button>
    </div>
  </header>
</template>
