import { computed, ref } from "vue";
import { acceptHMRUpdate, defineStore } from "pinia";
import type { NodeDetails, SuggestionNodeItem } from "@/lib/bindings";
import { MOCK_ITEMS, type MockScanItem } from "@/mocks/scanData";

export type DeleteMode = "trash" | "permanent";

export interface BasketEntry {
  item: MockScanItem;
  checked: boolean;
}

export interface RealBasketItem {
  nodeId: number;
  name: string;
  path: string;
  size: number;
  files: number;
  isDir: boolean;
  category: number;
  safety: number;
  safetyReason: string;
  checked: boolean;
}

export const useBasketStore = defineStore("basket", () => {
  // Entradas de ejemplo (usadas solo antes del primer escaneo real)
  const entries = ref<Array<{ id: string; checked: boolean }>>([
    { id: "nm", checked: true },
    { id: "tmp", checked: true },
    { id: "old", checked: false },
  ]);

  // Entradas reales del escaneo activo
  const realEntries = ref<RealBasketItem[]>([]);
  const deleteMode = ref<DeleteMode>("trash");

  const items = computed<BasketEntry[]>(() =>
    entries.value
      .map((entry) => {
        const item = MOCK_ITEMS[entry.id];
        if (!item) return null;
        return { item, checked: entry.checked };
      })
      .filter((entry): entry is BasketEntry => entry !== null),
  );

  const checkedItems = computed(() => items.value.filter((entry) => entry.checked));
  const checkedCount = computed(() => checkedItems.value.length);
  const totalCheckedGb = computed(() =>
    checkedItems.value.reduce((acc, entry) => acc + entry.item.sizeGb, 0),
  );

  const realCheckedItems = computed(() => realEntries.value.filter((e) => e.checked));
  const realCheckedCount = computed(() => realCheckedItems.value.length);
  const realTotalCheckedBytes = computed(() =>
    realCheckedItems.value.reduce((acc, entry) => acc + entry.size, 0),
  );

  function isInBasket(id: string): boolean {
    return entries.value.some((entry) => entry.id === id && entry.checked);
  }

  function toggleItem(id: string): void {
    const item = MOCK_ITEMS[id];
    if (!item || item.safety === "danger") return;

    const existing = entries.value.find((entry) => entry.id === id);
    if (existing) {
      existing.checked = !existing.checked;
      return;
    }
    entries.value.push({ id, checked: true });
  }

  function setChecked(id: string, checked: boolean): void {
    const existing = entries.value.find((entry) => entry.id === id);
    if (!existing) return;
    existing.checked = checked;
  }

  function isRealNodeInBasket(nodeId: number): boolean {
    return realEntries.value.some((entry) => entry.nodeId === nodeId && entry.checked);
  }

  function toggleRealNode(details: NodeDetails): void {
    // Nunca permitir añadir elementos protegidos del sistema ("No")
    if (details.safety === 2) return;

    const existing = realEntries.value.find((e) => e.nodeId === details.id);
    if (existing) {
      if (existing.checked) {
        realEntries.value = realEntries.value.filter((e) => e.nodeId !== details.id);
      } else {
        existing.checked = true;
      }
      return;
    }

    realEntries.value.push({
      nodeId: details.id,
      name: details.name,
      path: details.path,
      size: details.size,
      files: details.files,
      isDir: details.isDir,
      category: details.category,
      safety: details.safety,
      safetyReason: details.safetyReason,
      checked: true,
    });
  }

  function setRealChecked(nodeId: number, checked: boolean): void {
    const existing = realEntries.value.find((e) => e.nodeId === nodeId);
    if (!existing) return;
    existing.checked = checked;
  }

  function clearRealEntries(): void {
    realEntries.value = [];
  }

  function setAllRealChecked(checked: boolean): void {
    for (const entry of realEntries.value) {
      entry.checked = checked;
    }
  }

  function removeRealNode(nodeId: number): void {
    realEntries.value = realEntries.value.filter((e) => e.nodeId !== nodeId);
  }

  function removeRealNodes(nodeIds: number[], deletedPaths: string[] = []): void {
    if (nodeIds.length === 0 && deletedPaths.length === 0) return;
    const toRemove = new Set(nodeIds);
    const prefixes = deletedPaths.map((p) => {
      const normalized = p.toLowerCase().replace(/[\\/]+$/, "");
      return `${normalized}\\`;
    });

    realEntries.value = realEntries.value.filter((entry) => {
      if (toRemove.has(entry.nodeId)) return false;
      if (prefixes.length === 0) return true;
      const lowerPath = entry.path.toLowerCase();
      return !prefixes.some((prefix) => lowerPath.startsWith(prefix));
    });
  }

  function updateRealNodeSize(nodeId: number, size: number, files: number): void {
    const existing = realEntries.value.find((e) => e.nodeId === nodeId);
    if (!existing) return;
    existing.size = size;
    existing.files = files;
  }

  function areSuggestionItemsInBasket(itemsToCheck: SuggestionNodeItem[]): boolean {
    if (itemsToCheck.length === 0) return false;
    const checkedIds = new Set(
      realEntries.value.filter((e) => e.checked).map((e) => e.nodeId),
    );
    return itemsToCheck.every((item) => checkedIds.has(item.nodeId));
  }

  function toggleSuggestionItems(itemsToToggle: SuggestionNodeItem[]): void {
    if (itemsToToggle.length === 0) return;

    if (areSuggestionItemsInBasket(itemsToToggle)) {
      removeRealNodes(itemsToToggle.map((item) => item.nodeId));
      return;
    }

    for (const item of itemsToToggle) {
      if (item.safety === 2) continue;
      const existing = realEntries.value.find((e) => e.nodeId === item.nodeId);
      if (existing) {
        existing.checked = true;
        existing.size = item.size;
        existing.files = item.files;
        continue;
      }
      realEntries.value.push({
        nodeId: item.nodeId,
        name: item.name,
        path: item.path,
        size: item.size,
        files: item.files,
        isDir: item.isDir,
        category: item.category,
        safety: item.safety,
        safetyReason: item.safetyReason,
        checked: true,
      });
    }
  }

  function setDeleteMode(mode: DeleteMode): void {
    deleteMode.value = mode;
  }

  return {
    items,
    checkedItems,
    checkedCount,
    totalCheckedGb,
    realEntries,
    realCheckedItems,
    realCheckedCount,
    realTotalCheckedBytes,
    deleteMode,
    isInBasket,
    toggleItem,
    setChecked,
    isRealNodeInBasket,
    toggleRealNode,
    setRealChecked,
    setAllRealChecked,
    clearRealEntries,
    removeRealNode,
    removeRealNodes,
    updateRealNodeSize,
    areSuggestionItemsInBasket,
    toggleSuggestionItems,
    setDeleteMode,
  };
});

if (import.meta.hot) {
  import.meta.hot.accept(acceptHMRUpdate(useBasketStore, import.meta.hot));
}
