import { computed, ref } from "vue";
import { acceptHMRUpdate, defineStore } from "pinia";
import { Channel } from "@tauri-apps/api/core";
import {
  commands,
  type BreadcrumbItem,
  type CategoryShare,
  type ChildNode,
  type CleanupSuggestion,
  type DriveInfo,
  type NodeDetails,
  type ScanEvent,
  type ScanProgress,
  type ScanStats,
  type SearchResponse,
  type SortBy,
  type SortDir,
} from "@/lib/bindings";
import { useBasketStore } from "@/stores/basket";
import { useSettingsStore } from "@/stores/settings";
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

export type ScanStatus = "idle" | "scanning" | "finished" | "cancelled" | "error";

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

  const scanStatus = ref<ScanStatus>("idle");
  const scanProgress = ref<ScanProgress | null>(null);
  const scanStats = ref<ScanStats | null>(null);
  const scanError = ref<string | null>(null);

  // Navegación sobre el índice real (Fase 4+)
  const indexRevision = ref<number>(0);
  const currentNodeId = ref<number>(0);
  const selectedNodeId = ref<number | null>(null);
  const selectedNode = ref<ChildNode | null>(null);
  const selectedDetails = ref<NodeDetails | null>(null);
  const detailsLoading = ref<boolean>(false);
  const categoryBreakdown = ref<CategoryShare[]>([]);
  const breadcrumbs = ref<BreadcrumbItem[]>([]);
  const navHistory = ref<number[]>([0]);
  const navIndex = ref<number>(0);
  const sortBy = ref<SortBy>("size");
  const sortDir = ref<SortDir>("desc");

  // Búsqueda y filtros (Fase 7)
  const searchExtension = ref<string>("");
  const searchMinBytes = ref<number>(0);
  const searchOlderThanDays = ref<number>(0);
  const searchFilesOnly = ref<boolean>(false);
  const searchFiltersOpen = ref<boolean>(false);
  const searchLoading = ref<boolean>(false);
  const searchResponse = ref<SearchResponse | null>(null);

  // Sugerencias reales de limpieza (Fase 9)
  const realSuggestions = ref<CleanupSuggestion[]>([]);
  const suggestionsLoading = ref<boolean>(false);

  let detailsSeq = 0;
  let searchSeq = 0;
  let suggestionsSeq = 0;

  const realSuggestionsTotalBytes = computed(() =>
    realSuggestions.value.reduce((acc, s) => acc + s.totalBytes, 0),
  );

  const hasActiveSearch = computed(
    () =>
      searchQuery.value.trim().length > 0 ||
      searchExtension.value.trim().length > 0 ||
      searchMinBytes.value > 0 ||
      searchOlderThanDays.value > 0,
  );

  const hasRealIndex = computed(
    () => scanStatus.value === "finished" && scanStats.value !== null,
  );

  const canGoUp = computed(() => breadcrumbs.value.length > 1);
  const canGoBack = computed(() => navIndex.value > 0);
  const canGoForward = computed(() => navIndex.value < navHistory.value.length - 1);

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

  async function refreshBreadcrumbs(nodeId: number): Promise<void> {
    if (!isTauriEnv()) return;
    try {
      breadcrumbs.value = await commands.getBreadcrumbs(nodeId);
    } catch {
      breadcrumbs.value = [];
    }
  }

  async function loadDetails(nodeId: number): Promise<NodeDetails | null> {
    if (!isTauriEnv() || !hasRealIndex.value) return null;
    const seq = ++detailsSeq;
    detailsLoading.value = true;
    try {
      const details = await commands.getDetails(nodeId);
      if (seq === detailsSeq) {
        selectedDetails.value = details;
      }
      return details;
    } catch {
      return null;
    } finally {
      if (seq === detailsSeq) {
        detailsLoading.value = false;
      }
    }
  }

  async function loadCategoryBreakdown(nodeId: number): Promise<void> {
    if (!isTauriEnv() || !hasRealIndex.value) {
      categoryBreakdown.value = [];
      return;
    }
    try {
      categoryBreakdown.value = await commands.getCategoryBreakdown(nodeId);
    } catch {
      categoryBreakdown.value = [];
    }
  }

  async function enterNode(nodeId: number): Promise<void> {
    if (!hasRealIndex.value) return;
    if (nodeId === currentNodeId.value) return;

    currentNodeId.value = nodeId;
    selectedNodeId.value = null;
    selectedNode.value = null;

    const trimmed = navHistory.value.slice(0, navIndex.value + 1);
    trimmed.push(nodeId);
    navHistory.value = trimmed;
    navIndex.value = trimmed.length - 1;

    await Promise.all([
      refreshBreadcrumbs(nodeId),
      loadDetails(nodeId),
      loadCategoryBreakdown(nodeId),
    ]);
  }

  async function goUp(): Promise<void> {
    if (breadcrumbs.value.length <= 1) return;
    const parent = breadcrumbs.value[breadcrumbs.value.length - 2];
    if (!parent) return;
    await enterNode(parent.id);
  }

  async function goBack(): Promise<boolean> {
    if (navIndex.value <= 0) return false;
    navIndex.value -= 1;
    const prevId = navHistory.value[navIndex.value];
    currentNodeId.value = prevId;
    selectedNodeId.value = null;
    selectedNode.value = null;
    await Promise.all([
      refreshBreadcrumbs(prevId),
      loadDetails(prevId),
      loadCategoryBreakdown(prevId),
    ]);
    return true;
  }

  async function goForward(): Promise<boolean> {
    if (navIndex.value >= navHistory.value.length - 1) return false;
    navIndex.value += 1;
    const nextId = navHistory.value[navIndex.value];
    currentNodeId.value = nextId;
    selectedNodeId.value = null;
    selectedNode.value = null;
    await Promise.all([
      refreshBreadcrumbs(nextId),
      loadDetails(nextId),
      loadCategoryBreakdown(nextId),
    ]);
    return true;
  }

  function selectRealNode(node: ChildNode): void {
    selectedNodeId.value = node.id;
    selectedNode.value = node;
    void loadDetails(node.id);
  }

  function selectRealNodeById(nodeId: number): void {
    selectedNodeId.value = nodeId;
    void loadDetails(nodeId);
  }

  async function runSearch(): Promise<void> {
    if (!isTauriEnv() || !hasRealIndex.value || !hasActiveSearch.value) {
      searchResponse.value = null;
      searchLoading.value = false;
      return;
    }

    const seq = ++searchSeq;
    searchLoading.value = true;
    try {
      const ext = searchExtension.value.trim();
      const res = await commands.search({
        text: searchQuery.value.trim(),
        extension: ext.length > 0 ? ext : null,
        minBytes: searchMinBytes.value,
        olderThanDays: searchOlderThanDays.value,
        filesOnly: searchFilesOnly.value,
        limit: 200,
      });
      if (seq === searchSeq) {
        searchResponse.value = res;
      }
    } catch {
      if (seq === searchSeq) {
        searchResponse.value = null;
      }
    } finally {
      if (seq === searchSeq) {
        searchLoading.value = false;
      }
    }
  }

  function clearSearch(): void {
    searchQuery.value = "";
    searchExtension.value = "";
    searchMinBytes.value = 0;
    searchOlderThanDays.value = 0;
    searchFilesOnly.value = false;
    searchResponse.value = null;
    searchLoading.value = false;
  }

  async function loadSuggestions(): Promise<void> {
    if (!isTauriEnv()) return;
    const seq = ++suggestionsSeq;
    suggestionsLoading.value = true;
    try {
      const list = await commands.getSuggestions();
      if (seq === suggestionsSeq) {
        realSuggestions.value = list;
      }
    } catch {
      if (seq === suggestionsSeq) {
        realSuggestions.value = [];
      }
    } finally {
      if (seq === suggestionsSeq) {
        suggestionsLoading.value = false;
      }
    }
  }

  function applyDeletionSummary(freedBytes: number, deletedIds: number[]): void {
    if (scanStats.value && freedBytes > 0) {
      scanStats.value = {
        ...scanStats.value,
        totalBytes: Math.max(0, scanStats.value.totalBytes - freedBytes),
      };
    }
    const deletedSet = new Set(deletedIds);
    if (selectedNodeId.value !== null && deletedSet.has(selectedNodeId.value)) {
      selectedNodeId.value = null;
      selectedNode.value = null;
    }
    indexRevision.value += 1;
    void loadDetails(selectedNodeId.value ?? currentNodeId.value);
    void loadCategoryBreakdown(currentNodeId.value);
    void loadSuggestions();
    void loadDrives();
  }

  function toggleSort(column: SortBy): void {
    if (sortBy.value === column) {
      sortDir.value = sortDir.value === "desc" ? "asc" : "desc";
      return;
    }
    sortBy.value = column;
    sortDir.value = column === "name" ? "asc" : "desc";
  }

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

  function syncActiveDriveFromPath(path: string): void {
    const match = path.match(/^([A-Za-z]:)/);
    if (!match) return;
    const letter = match[1].toUpperCase();
    if (drives.value.some((d) => d.letter === letter)) {
      activeDriveLetter.value = letter;
    }
  }

  async function startScan(path?: string): Promise<void> {
    const nextPath = (path ?? targetPath.value).trim();
    if (!nextPath) return;

    targetPath.value = nextPath;
    lastScannedPath.value = nextPath;
    syncActiveDriveFromPath(nextPath);

    scanStatus.value = "scanning";
    scanProgress.value = {
      files: 0,
      dirs: 0,
      bytes: 0,
      inaccessibleFolders: 0,
      currentPath: nextPath,
      elapsedMs: 0,
    };
    scanError.value = null;
    currentNodeId.value = 0;
    selectedNodeId.value = null;
    selectedNode.value = null;
    selectedDetails.value = null;
    categoryBreakdown.value = [];
    realSuggestions.value = [];
    breadcrumbs.value = [];
    navHistory.value = [0];
    navIndex.value = 0;
    clearSearch();
    useBasketStore().clearRealEntries();

    if (!isTauriEnv()) {
      scanStatus.value = "finished";
      return;
    }

    const channel = new Channel<ScanEvent>();
    channel.onmessage = (msg) => {
      if (msg.event === "progress") {
        scanProgress.value = msg.data;
        return;
      }
      if (msg.event === "finished") {
        scanStats.value = msg.data;
        scanStatus.value = "finished";
        void refreshBreadcrumbs(0);
        void loadDetails(0);
        void loadCategoryBreakdown(0);
        void loadSuggestions();
        return;
      }
      if (msg.event === "cancelled") {
        scanStatus.value = "cancelled";
        return;
      }
      if (msg.event === "error") {
        scanError.value = msg.data.message;
        scanStatus.value = "error";
      }
    };

    try {
      const excluded = useSettingsStore().excludedPaths;
      await commands.startScan(nextPath, excluded.length > 0 ? excluded : null, channel);
    } catch (err) {
      scanError.value = err instanceof Error ? err.message : String(err);
      scanStatus.value = "error";
    }
  }

  async function cancelScan(): Promise<void> {
    if (!isTauriEnv()) {
      scanStatus.value = "cancelled";
      return;
    }
    try {
      await commands.cancelScan();
    } catch {
      // Ignorar si ya terminó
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
    syncActiveDriveFromPath(trimmed);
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
    scanStatus,
    scanProgress,
    scanStats,
    scanError,
    hasRealIndex,
    indexRevision,
    currentNodeId,
    selectedNodeId,
    selectedNode,
    selectedDetails,
    detailsLoading,
    categoryBreakdown,
    breadcrumbs,
    canGoUp,
    canGoBack,
    canGoForward,
    sortBy,
    sortDir,
    searchExtension,
    searchMinBytes,
    searchOlderThanDays,
    searchFilesOnly,
    searchFiltersOpen,
    searchLoading,
    searchResponse,
    hasActiveSearch,
    suggestions,
    suggestionsTotalGb,
    realSuggestions,
    suggestionsLoading,
    realSuggestionsTotalBytes,
    filteredTreeRows,
    categoryShares: MOCK_CATEGORY_SHARES,
    stats: MOCK_SCAN_STATS,
    loadDrives,
    loadDetails,
    loadSuggestions,
    startScan,
    cancelScan,
    enterNode,
    goUp,
    goBack,
    goForward,
    selectRealNode,
    selectRealNodeById,
    runSearch,
    clearSearch,
    applyDeletionSummary,
    toggleSort,
    selectItem,
    selectDrive,
    selectCustomFolder,
  };
});

if (import.meta.hot) {
  import.meta.hot.accept(acceptHMRUpdate(useScanStore, import.meta.hot));
}
