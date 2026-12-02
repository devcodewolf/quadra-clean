import { ref } from "vue";
import { acceptHMRUpdate, defineStore } from "pinia";
import { load, type Store } from "@tauri-apps/plugin-store";
import { useBasketStore, type DeleteMode } from "@/stores/basket";
import { useUiStore, type ThemePreference } from "@/stores/ui";

const STORE_FILE = "settings.json";
const LOCAL_STORAGE_KEY = "quadraclean-settings";

interface PersistedSettings {
  theme?: ThemePreference;
  defaultDeleteMode?: DeleteMode;
  excludedPaths?: string[];
}

function isTauriEnv(): boolean {
  return typeof window !== "undefined" && "__TAURI_INTERNALS__" in window;
}

export const useSettingsStore = defineStore("settings", () => {
  const defaultDeleteMode = ref<DeleteMode>("trash");
  const excludedPaths = ref<string[]>([]);
  const settingsOpen = ref<boolean>(false);
  const loaded = ref<boolean>(false);

  let storeHandle: Store | null = null;

  async function getStore(): Promise<Store | null> {
    if (!isTauriEnv()) return null;
    if (storeHandle) return storeHandle;
    try {
      storeHandle = await load(STORE_FILE, { autoSave: true, defaults: {} });
      return storeHandle;
    } catch {
      return null;
    }
  }

  function saveLocalFallback(data: PersistedSettings): void {
    try {
      const current = readLocalFallback();
      localStorage.setItem(LOCAL_STORAGE_KEY, JSON.stringify({ ...current, ...data }));
    } catch {
      // Ignorar errores de cuota de localStorage
    }
  }

  function readLocalFallback(): PersistedSettings {
    try {
      const raw = localStorage.getItem(LOCAL_STORAGE_KEY);
      if (!raw) return {};
      return JSON.parse(raw) as PersistedSettings;
    } catch {
      return {};
    }
  }

  async function persistKey<K extends keyof PersistedSettings>(
    key: K,
    value: PersistedSettings[K],
  ): Promise<void> {
    saveLocalFallback({ [key]: value });
    const store = await getStore();
    if (!store) return;
    try {
      await store.set(key, value);
      await store.save();
    } catch {
      // Ignorar si no se pudo escribir en disco
    }
  }

  async function loadSettings(): Promise<void> {
    if (loaded.value) return;
    loaded.value = true;

    const uiStore = useUiStore();
    const basketStore = useBasketStore();

    const fallback = readLocalFallback();
    const store = await getStore();

    let savedTheme = fallback.theme;
    let savedMode = fallback.defaultDeleteMode;
    let savedExcluded = fallback.excludedPaths;

    if (store) {
      try {
        const t = await store.get<ThemePreference>("theme");
        if (t === "system" || t === "dark" || t === "light") savedTheme = t;

        const m = await store.get<DeleteMode>("defaultDeleteMode");
        if (m === "trash" || m === "permanent") savedMode = m;

        const ex = await store.get<string[]>("excludedPaths");
        if (Array.isArray(ex)) {
          savedExcluded = ex.filter((item): item is string => typeof item === "string");
        }
      } catch {
        // Usar valores de respaldo
      }
    }

    if (savedTheme) {
      uiStore.setTheme(savedTheme);
    }
    if (savedMode) {
      defaultDeleteMode.value = savedMode;
      basketStore.setDeleteMode(savedMode);
    }
    if (savedExcluded) {
      excludedPaths.value = savedExcluded;
    }
  }

  function setTheme(theme: ThemePreference): void {
    useUiStore().setTheme(theme);
    void persistKey("theme", theme);
  }

  function setDefaultDeleteMode(mode: DeleteMode): void {
    defaultDeleteMode.value = mode;
    useBasketStore().setDeleteMode(mode);
    void persistKey("defaultDeleteMode", mode);
  }

  function addExcludedPath(path: string): void {
    const trimmed = path.trim().replace(/[\\/]+$/, "");
    if (!trimmed) return;
    const exists = excludedPaths.value.some(
      (p) => p.toLowerCase() === trimmed.toLowerCase(),
    );
    if (exists) return;
    excludedPaths.value = [...excludedPaths.value, trimmed];
    void persistKey("excludedPaths", excludedPaths.value);
  }

  function removeExcludedPath(path: string): void {
    excludedPaths.value = excludedPaths.value.filter((p) => p !== path);
    void persistKey("excludedPaths", excludedPaths.value);
  }

  function openSettings(): void {
    settingsOpen.value = true;
  }

  return {
    defaultDeleteMode,
    excludedPaths,
    settingsOpen,
    loadSettings,
    setTheme,
    setDefaultDeleteMode,
    addExcludedPath,
    removeExcludedPath,
    openSettings,
  };
});

if (import.meta.hot) {
  import.meta.hot.accept(acceptHMRUpdate(useSettingsStore, import.meta.hot));
}
