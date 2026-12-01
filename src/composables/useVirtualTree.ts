import { computed, ref, watch } from "vue";
import { commands, type ChildNode } from "@/lib/bindings";
import { useScanStore } from "@/stores/scan";

const PAGE_SIZE = 200;

interface CachedFolder {
  items: ChildNode[];
  totalCount: number;
  parentSize: number;
  loading: boolean;
}

export type FlatTreeRow =
  | {
      kind: "node";
      key: string;
      node: ChildNode;
      depth: number;
      parentSize: number;
      expanded: boolean;
    }
  | {
      kind: "loadMore";
      key: string;
      parentId: number;
      depth: number;
      remaining: number;
      loading: boolean;
    };

export function useVirtualTree() {
  const scanStore = useScanStore();

  const expandedIds = ref<Set<number>>(new Set());
  const cache = ref<Map<number, CachedFolder>>(new Map());
  const rootLoading = ref<boolean>(false);

  async function fetchChildrenPage(parentId: number, offset: number): Promise<void> {
    if (!scanStore.hasRealIndex) return;

    const existing = cache.value.get(parentId);
    if (existing?.loading) return;

    const nextMap = new Map(cache.value);
    nextMap.set(parentId, {
      items: offset === 0 ? [] : (existing?.items ?? []),
      totalCount: existing?.totalCount ?? 0,
      parentSize: existing?.parentSize ?? 0,
      loading: true,
    });
    cache.value = nextMap;
    if (parentId === scanStore.currentNodeId && offset === 0) {
      rootLoading.value = true;
    }

    try {
      const page = await commands.getChildren(
        parentId,
        offset,
        PAGE_SIZE,
        scanStore.sortBy,
        scanStore.sortDir,
      );

      const updated = new Map(cache.value);
      const prevItems = offset === 0 ? [] : (updated.get(parentId)?.items ?? []);
      updated.set(parentId, {
        items: offset === 0 ? page.items : [...prevItems, ...page.items],
        totalCount: page.totalCount,
        parentSize: page.parentSize,
        loading: false,
      });
      cache.value = updated;
    } catch {
      const updated = new Map(cache.value);
      const prev = updated.get(parentId);
      if (prev) {
        updated.set(parentId, { ...prev, loading: false });
        cache.value = updated;
      }
    } finally {
      if (parentId === scanStore.currentNodeId) {
        rootLoading.value = false;
      }
    }
  }

  async function resetAndLoadCurrent(): Promise<void> {
    expandedIds.value = new Set();
    cache.value = new Map();
    if (!scanStore.hasRealIndex) return;
    await fetchChildrenPage(scanStore.currentNodeId, 0);
  }

  async function toggleExpand(node: ChildNode): Promise<void> {
    if (!node.isDir || !node.hasChildren) return;

    const nextExpanded = new Set(expandedIds.value);
    if (nextExpanded.has(node.id)) {
      nextExpanded.delete(node.id);
      expandedIds.value = nextExpanded;
      return;
    }

    nextExpanded.add(node.id);
    expandedIds.value = nextExpanded;

    if (!cache.value.has(node.id)) {
      await fetchChildrenPage(node.id, 0);
    }
  }

  function collapseNode(nodeId: number): boolean {
    if (!expandedIds.value.has(nodeId)) return false;
    const nextExpanded = new Set(expandedIds.value);
    nextExpanded.delete(nodeId);
    expandedIds.value = nextExpanded;
    return true;
  }

  async function loadMore(parentId: number): Promise<void> {
    const entry = cache.value.get(parentId);
    if (!entry || entry.loading) return;
    if (entry.items.length >= entry.totalCount) return;
    await fetchChildrenPage(parentId, entry.items.length);
  }

  const currentFolderSize = computed(() => {
    const entry = cache.value.get(scanStore.currentNodeId);
    return entry?.parentSize ?? scanStore.scanStats?.totalBytes ?? 0;
  });

  const flatRows = computed<FlatTreeRow[]>(() => {
    if (!scanStore.hasRealIndex) return [];

    const out: FlatTreeRow[] = [];

    function appendChildren(parentId: number, depth: number): void {
      const entry = cache.value.get(parentId);
      if (!entry) return;

      for (const child of entry.items) {
        const isExpanded = expandedIds.value.has(child.id);
        out.push({
          kind: "node",
          key: `n-${child.id}`,
          node: child,
          depth,
          parentSize: entry.parentSize,
          expanded: isExpanded,
        });

        if (isExpanded && child.isDir) {
          appendChildren(child.id, depth + 1);
        }
      }

      const remaining = entry.totalCount - entry.items.length;
      if (remaining > 0) {
        out.push({
          kind: "loadMore",
          key: `more-${parentId}`,
          parentId,
          depth,
          remaining,
          loading: entry.loading,
        });
      }
    }

    appendChildren(scanStore.currentNodeId, 0);
    return out;
  });

  watch(
    () => [
      scanStore.hasRealIndex,
      scanStore.indexRevision,
      scanStore.scanStats?.rootPath,
      scanStore.scanStats?.durationMs,
      scanStore.currentNodeId,
      scanStore.sortBy,
      scanStore.sortDir,
    ],
    () => {
      void resetAndLoadCurrent();
    },
    { immediate: true },
  );

  return {
    flatRows,
    rootLoading,
    currentFolderSize,
    toggleExpand,
    collapseNode,
    loadMore,
  };
}
