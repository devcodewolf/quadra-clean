import { computed, ref } from "vue";
import { defineStore } from "pinia";
import { commands, type DriveInfo } from "@/lib/bindings";
import { bytesToGb } from "@/lib/format";
import {
  MOCK_CATEGORY_SHARES,
  MOCK_DRIVES,
  MOCK_ITEMS,
  MOCK_SCAN_STATS,
  MOCK_SUGGESTIONS,
  MOCK_TREE_ROWS,
  type MockScanItem,
} from "@/mocks/scanData";

const GIB = 1024 ** 3;

function fallbackMockDrives(): DriveInfo[] {
  return MOCK_DRIVES.map((d) => ({
    letter: d.letter,
    mountPoint: `${d.letter}\\`,
    label: d.label.replace(/\s*\([A-Z]:\)\s*$/, ""),
    kind: d.kind,
    fileSystem: d.fs,
    totalBytes: Math.round(d.totalGb * GIB),
    usedBytes: Math.round(d.usedGb * GIB),
    availableBytes: Math.round((d.totalGb - d.usedGb) * GIB),
    isSystem: d.isSystem,
  }));
}

function isTauriEnv(): boolean {
  return typeof window !== "undefined" && "__TAURI_INTERNALS__" in window;
}

export const useScanStore = defineStore("scan", () => {
  const drives = ref<DriveInfo[]>([]);
  const drivesLoading = ref<boolean>(false);
  const drivesError = ref<string | null>(null);
  const activeDriveLetter = ref<string>("C:");
  const targetPath = ref<string>("C:\\");
  const selectedItemId = ref<string>("nm");
  const searchQuery = ref<string>("");
  const lastScannedPath = ref<string | null>(null);

  const activeDrive = computed<DriveInfo>(() => {
    const found = drives.value.find((d) => d.letter === activeDriveLetter.value);
    if (found) return found;
    if (drives.value.length > 0) return drives.value[0];
    return fallbackMockDrives()[0];
  });

  const activeDriveUsedGb = computed(() => bytesToGb(activeDrive.value.usedBytes));
  const activeDriveTotalGb = computed(() => bytesToGb(activeDrive.value.totalBytes));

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

  async function loadDrives(): Promise<void> {
    drivesLoading.value = true;
    drivesError.value = null;

    if (!isTauriEnv()) {
      drives.value = fallbackMockDrives();
      drivesLoading.value = false;
      return;
    }

    try {
      const list = await commands.listDrives();
      drives.value = list;
      if (list.length > 0 && !list.some((d) => d.letter === activeDriveLetter.value)) {
        activeDriveLetter.value = list[0].letter;
        targetPath.value = list[0].mountPoint;
      }
    } catch (err) {
      drivesError.value =
        err instanceof Error ? err.message : "No se pudieron cargar las unidades del PC.";
    } finally {
      drivesLoading.value = false;
    }
  }

  function selectItem(id: string): void {
    if (!MOCK_ITEMS[id]) return;
    selectedItemId.value = id;
  }

  function selectDrive(letter: string): void {
    const found = drives.value.find((d) => d.letter === letter);
    if (!found) return;
    activeDriveLetter.value = found.letter;
    targetPath.value = found.mountPoint;
    lastScannedPath.value = found.mountPoint;
  }

  function selectCustomFolder(folderPath: string): void {
    const trimmed = folderPath.trim();
    if (!trimmed) return;
    targetPath.value = trimmed;
    lastScannedPath.value = trimmed;

    const match = trimmed.match(/^([A-Za-z]:)/);
    if (match) {
      const letter = match[1].toUpperCase();
      if (drives.value.some((d) => d.letter === letter)) {
        activeDriveLetter.value = letter;
      }
    }
  }

  return {
    drives,
    drivesLoading,
    drivesError,
    activeDriveLetter,
    activeDrive,
    activeDriveUsedGb,
    activeDriveTotalGb,
    targetPath,
    selectedItemId,
    selectedItem,
    searchQuery,
    lastScannedPath,
    suggestions,
    suggestionsTotalGb,
    filteredTreeRows,
    categoryShares: MOCK_CATEGORY_SHARES,
    stats: MOCK_SCAN_STATS,
    loadDrives,
    selectItem,
    selectDrive,
    selectCustomFolder,
  };
});
