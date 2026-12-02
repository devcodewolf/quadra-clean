<script setup lang="ts">
import { computed, onMounted } from "vue";
import { RouterView } from "vue-router";
import { Monitor, Moon, Settings, Sun } from "@lucide/vue";
import TitleBar from "@/components/TitleBar.vue";
import SettingsDialog from "@/components/SettingsDialog.vue";
import { useUiStore, type ThemePreference } from "@/stores/ui";
import { useSettingsStore } from "@/stores/settings";

const uiStore = useUiStore();
const settingsStore = useSettingsStore();

onMounted(() => {
  uiStore.initTheme();
  void settingsStore.loadSettings();
});

const themeLabel = computed(() => {
  if (uiStore.theme === "dark") return "Tema oscuro";
  if (uiStore.theme === "light") return "Tema claro (crema)";
  return "Tema del sistema";
});

function handleCycleTheme(): void {
  const order: ThemePreference[] = ["system", "dark", "light"];
  const nextIndex = (order.indexOf(uiStore.theme) + 1) % order.length;
  settingsStore.setTheme(order[nextIndex]);
}
</script>

<template>
  <div class="h-screen flex flex-col bg-background text-foreground overflow-hidden">
    <TitleBar>
      <template #actions>
        <button
          type="button"
          :title="`${themeLabel} — clic para cambiar`"
          :aria-label="themeLabel"
          class="h-11 px-3 inline-flex items-center gap-1.5 text-xs text-muted-foreground hover:bg-accent hover:text-foreground transition-colors duration-150 cursor-pointer"
          @click="handleCycleTheme"
        >
          <Monitor v-if="uiStore.theme === 'system'" class="size-3.5" :stroke-width="1.5" />
          <Moon v-else-if="uiStore.theme === 'dark'" class="size-3.5" :stroke-width="1.5" />
          <Sun v-else class="size-3.5" :stroke-width="1.5" />
          <span class="hidden sm:inline">
            {{ uiStore.theme === "system" ? "Sistema" : uiStore.theme === "dark" ? "Oscuro" : "Crema" }}
          </span>
        </button>

        <button
          type="button"
          title="Ajustes"
          aria-label="Ajustes"
          class="h-11 px-3 inline-flex items-center justify-center text-muted-foreground hover:bg-accent hover:text-foreground transition-colors duration-150 cursor-pointer"
          @click="settingsStore.openSettings"
        >
          <Settings class="size-3.5" :stroke-width="1.6" />
        </button>
      </template>
    </TitleBar>

    <div class="flex-1 min-h-0 flex flex-col overflow-hidden">
      <RouterView />
    </div>

    <SettingsDialog />
  </div>
</template>
