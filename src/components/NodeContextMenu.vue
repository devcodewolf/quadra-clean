<script setup lang="ts">
import { computed, onMounted, onUnmounted } from "vue";
import {
  Copy,
  ExternalLink,
  FolderInput,
  FolderOpen,
  Lock,
  Trash2,
} from "@lucide/vue";
import { commands, type NodeDetails } from "@/lib/bindings";
import { useBasketStore } from "@/stores/basket";
import { useScanStore } from "@/stores/scan";

export interface ContextMenuState {
  open: boolean;
  x: number;
  y: number;
  details: NodeDetails | null;
}

interface Props {
  state: ContextMenuState;
}

const props = defineProps<Props>();
const emit = defineEmits<{ close: [] }>();

const scanStore = useScanStore();
const basketStore = useBasketStore();

const isProtected = computed(() => props.state.details?.safety === 2);
const inBasket = computed(() =>
  props.state.details ? basketStore.isRealNodeInBasket(props.state.details.id) : false,
);

const positionStyle = computed(() => {
  const menuW = 240;
  const menuH = 220;
  const maxX = Math.max(8, window.innerWidth - menuW - 8);
  const maxY = Math.max(8, window.innerHeight - menuH - 8);
  return {
    left: `${Math.min(props.state.x, maxX)}px`,
    top: `${Math.min(props.state.y, maxY)}px`,
  };
});

function close(): void {
  emit("close");
}

function handleKeydown(event: KeyboardEvent): void {
  if (event.key === "Escape" && props.state.open) {
    close();
  }
}

function handleEnterFolder(): void {
  if (!props.state.details?.isDir) return;
  void scanStore.enterNode(props.state.details.id);
  close();
}

function handleToggleBasket(): void {
  if (!props.state.details || isProtected.value) return;
  basketStore.toggleRealNode(props.state.details);
  close();
}

async function handleOpenSteam(): Promise<void> {
  const appid = props.state.details?.steamAppid;
  if (!appid) return;
  try {
    await commands.openSteamUninstall(appid);
  } catch {
    // Ignorar
  }
  close();
}

async function handleRevealExplorer(): Promise<void> {
  if (!props.state.details) return;
  try {
    await commands.revealInExplorer(props.state.details.id);
  } catch {
    // Ignorar
  }
  close();
}

async function handleCopyPath(): Promise<void> {
  if (!props.state.details) return;
  try {
    await navigator.clipboard.writeText(props.state.details.path);
  } catch {
    // Ignorar
  }
  close();
}

onMounted(() => {
  window.addEventListener("keydown", handleKeydown);
});

onUnmounted(() => {
  window.removeEventListener("keydown", handleKeydown);
});
</script>

<template>
  <Teleport to="body">
    <div
      v-if="props.state.open && props.state.details"
      class="fixed inset-0 z-50"
      @click="close"
      @contextmenu.prevent="close"
    >
      <div
        role="menu"
        class="fixed w-[240px] rounded-xl border border-border-strong bg-popover p-1.5 shadow-lg text-[13px] text-popover-foreground"
        :style="positionStyle"
        @click.stop
      >
        <div class="px-2.5 py-1.5 border-b border-border mb-1">
          <p class="font-semibold text-xs text-foreground truncate">
            {{ props.state.details.name }}
          </p>
        </div>

        <button
          v-if="props.state.details.isDir"
          type="button"
          role="menuitem"
          class="w-full flex items-center gap-2.5 px-2.5 py-2 rounded-lg text-left hover:bg-accent hover:text-foreground transition-colors cursor-pointer"
          @click="handleEnterFolder"
        >
          <FolderInput class="size-4 text-primary shrink-0" :stroke-width="1.5" />
          <span>Entrar en esta carpeta</span>
        </button>

        <button
          type="button"
          role="menuitem"
          :disabled="isProtected"
          class="w-full flex items-center gap-2.5 px-2.5 py-2 rounded-lg text-left transition-colors"
          :class="
            isProtected
              ? 'text-muted-foreground opacity-60 cursor-not-allowed'
              : 'hover:bg-accent hover:text-foreground cursor-pointer'
          "
          @click="handleToggleBasket"
        >
          <Lock v-if="isProtected" class="size-4 text-danger shrink-0" :stroke-width="1.5" />
          <Trash2 v-else class="size-4 text-safe shrink-0" :stroke-width="1.5" />
          <span>
            {{
              isProtected
                ? "Protegido por el sistema"
                : inBasket
                  ? "Quitar de la cesta"
                  : "Añadir a la cesta"
            }}
          </span>
        </button>

        <button
          v-if="props.state.details.steamAppid"
          type="button"
          role="menuitem"
          class="w-full flex items-center gap-2.5 px-2.5 py-2 rounded-lg text-left hover:bg-accent hover:text-foreground transition-colors cursor-pointer"
          @click="handleOpenSteam"
        >
          <ExternalLink class="size-4 text-cat-games shrink-0" :stroke-width="1.5" />
          <span>Desinstalar en Steam</span>
        </button>

        <div class="my-1 border-t border-border" />

        <button
          type="button"
          role="menuitem"
          class="w-full flex items-center gap-2.5 px-2.5 py-2 rounded-lg text-left hover:bg-accent hover:text-foreground transition-colors cursor-pointer"
          @click="handleRevealExplorer"
        >
          <FolderOpen class="size-4 text-muted-foreground shrink-0" :stroke-width="1.5" />
          <span>Abrir en el Explorador</span>
        </button>

        <button
          type="button"
          role="menuitem"
          class="w-full flex items-center gap-2.5 px-2.5 py-2 rounded-lg text-left hover:bg-accent hover:text-foreground transition-colors cursor-pointer"
          @click="handleCopyPath"
        >
          <Copy class="size-4 text-muted-foreground shrink-0" :stroke-width="1.5" />
          <span>Copiar ruta</span>
        </button>
      </div>
    </div>
  </Teleport>
</template>
