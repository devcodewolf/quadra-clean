import { computed, ref } from "vue";
import { defineStore } from "pinia";

export type ThemePreference = "system" | "light" | "dark";
export type ViewMode = "map" | "tree" | "both";

const THEME_STORAGE_KEY = "quadra-theme";

function readInitialTheme(): ThemePreference {
  const saved = localStorage.getItem(THEME_STORAGE_KEY);
  if (saved === "light" || saved === "dark" || saved === "system") {
    return saved;
  }
  return "system";
}

export const useUiStore = defineStore("ui", () => {
  const theme = ref<ThemePreference>(readInitialTheme());
  const systemPrefersDark = ref<boolean>(
    window.matchMedia("(prefers-color-scheme: dark)").matches,
  );
  const activeView = ref<ViewMode>("map");

  const resolvedTheme = computed<"light" | "dark">(() => {
    if (theme.value === "system") {
      return systemPrefersDark.value ? "dark" : "light";
    }
    return theme.value;
  });

  function applyTheme(): void {
    document.documentElement.classList.toggle("dark", resolvedTheme.value === "dark");
  }

  function setTheme(next: ThemePreference): void {
    theme.value = next;
    localStorage.setItem(THEME_STORAGE_KEY, next);
    applyTheme();
  }

  function cycleTheme(): void {
    const order: ThemePreference[] = ["system", "dark", "light"];
    const nextIndex = (order.indexOf(theme.value) + 1) % order.length;
    setTheme(order[nextIndex]);
  }

  function setView(view: ViewMode): void {
    activeView.value = view;
  }

  let initialized = false;
  function initTheme(): void {
    if (initialized) return;
    initialized = true;
    const media = window.matchMedia("(prefers-color-scheme: dark)");
    media.addEventListener("change", (event) => {
      systemPrefersDark.value = event.matches;
      applyTheme();
    });
    applyTheme();
  }

  return {
    theme,
    resolvedTheme,
    activeView,
    setTheme,
    cycleTheme,
    setView,
    initTheme,
  };
});
