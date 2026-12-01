import { computed, ref } from "vue";
import { defineStore } from "pinia";
import { MOCK_ITEMS, type MockScanItem } from "@/mocks/scanData";

export type DeleteMode = "trash" | "permanent";

export interface BasketEntry {
  item: MockScanItem;
  checked: boolean;
}

export const useBasketStore = defineStore("basket", () => {
  const entries = ref<Array<{ id: string; checked: boolean }>>([
    { id: "nm", checked: true },
    { id: "tmp", checked: true },
    { id: "old", checked: false },
  ]);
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

  function setDeleteMode(mode: DeleteMode): void {
    deleteMode.value = mode;
  }

  return {
    items,
    checkedItems,
    checkedCount,
    totalCheckedGb,
    deleteMode,
    isInBasket,
    toggleItem,
    setChecked,
    setDeleteMode,
  };
});
