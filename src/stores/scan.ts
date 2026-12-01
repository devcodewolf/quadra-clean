import { computed, ref } from "vue";
import { defineStore } from "pinia";
import {
  MOCK_CATEGORY_SHARES,
  MOCK_DRIVES,
  MOCK_ITEMS,
  MOCK_SCAN_STATS,
  MOCK_SUGGESTIONS,
  MOCK_TREE_ROWS,
  type MockDrive,
  type MockScanItem,
} from "@/mocks/scanData";

export const useScanStore = defineStore("scan", () => {
  const drives = ref<MockDrive[]>(MOCK_DRIVES);
  const activeDriveId = ref<string>("C");
  const selectedItemId = ref<string>("nm");
  const searchQuery = ref<string>("");
  const lastScannedPath = ref<string>("C:\\");

  const activeDrive = computed<MockDrive>(() => {
    return drives.value.find((d) => d.id === activeDriveId.value) ?? drives.value[0];
  });

  const selectedItem = computed<MockScanItem>(() => {
    return MOCK_ITEMS[selectedItemId.value] ?? MOCK_ITEMS.nm;
  });

  const suggestions = computed(() =>
    MOCK_SUGGESTIONS.map((s) => ({
      ...s,
      item: MOCK_ITEMS[s.itemId],
    })),
  );

  const suggestionsTotalGb = computed(() =>
    suggestions.value.reduce((acc, s) => acc + s.item.sizeGb, 0),
  );

  const filteredTreeRows = computed(() => {
    const q = searchQuery.value.trim().toLowerCase();
    if (!q) return MOCK_TREE_ROWS;
    return MOCK_TREE_ROWS.filter((row) => row.name.toLowerCase().includes(q));
  });

  function selectItem(id: string): void {
    if (!MOCK_ITEMS[id]) return;
    selectedItemId.value = id;
  }

  function selectDrive(id: string): void {
    const found = drives.value.find((d) => d.id === id);
    if (!found) return;
    activeDriveId.value = id;
    lastScannedPath.value = `${found.letter}\\`;
  }

  return {
    drives,
    activeDriveId,
    activeDrive,
    selectedItemId,
    selectedItem,
    searchQuery,
    lastScannedPath,
    suggestions,
    suggestionsTotalGb,
    filteredTreeRows,
    categoryShares: MOCK_CATEGORY_SHARES,
    stats: MOCK_SCAN_STATS,
    selectItem,
    selectDrive,
  };
});
