<script setup lang="ts">
import { Lock } from "@lucide/vue";
import SafetyBadge from "@/components/SafetyBadge.vue";
import { useScanStore } from "@/stores/scan";

const scanStore = useScanStore();

function tileRing(id: string): string {
  if (scanStore.selectedItemId !== id) return "";
  return "ring-2 ring-inset ring-foreground outline outline-2 -outline-offset-4 outline-background";
}
</script>

<template>
  <div class="relative w-full h-[540px] rounded-xl bg-background border border-border overflow-hidden select-none">
    <!-- Users\Raul (38.2% x 100%) -->
    <div class="absolute p-[3px] left-0 top-0 w-[38.2%] h-full">
      <div class="h-full bg-card border border-border rounded-[9px] p-1 flex flex-col gap-1">
        <div class="flex justify-between gap-2 px-1.5 py-0.5 text-[11px] text-text-secondary whitespace-nowrap">
          <span>Users\Raul</span>
          <span class="num">182 GB</span>
        </div>

        <div class="flex-1 min-h-0 flex flex-col gap-[3px]">
          <!-- Row 1: Vídeos + AppData -->
          <div class="flex-[86] min-h-0 flex gap-[3px]">
            <button
              type="button"
              class="flex-[48] min-w-0 text-left rounded-sm p-2.5 flex flex-col gap-0.5 overflow-hidden bg-cat-video text-tile-foreground hover:brightness-108 transition duration-150 cursor-pointer"
              :class="tileRing('vid')"
              @click="scanStore.selectItem('vid')"
            >
              <span class="text-sm font-semibold inline-flex items-center gap-1.5 truncate">
                <SafetyBadge variant="dot" level="care" />
                Vídeos
              </span>
              <span class="num text-xs">48,2 GB</span>
            </button>

            <div
              class="flex-[38] min-w-0 rounded-sm p-[3px] flex flex-col gap-[3px] bg-surface-2 border border-border"
              :class="tileRing('app')"
            >
              <button
                type="button"
                class="text-left text-[11px] px-1.5 py-0.5 flex justify-between gap-1.5 text-text-secondary whitespace-nowrap hover:text-foreground cursor-pointer"
                @click="scanStore.selectItem('app')"
              >
                <span class="inline-flex items-center gap-1.5 truncate">
                  <SafetyBadge variant="dot" level="care" />
                  AppData
                </span>
                <span class="num">38,1 GB</span>
              </button>

              <div class="flex-[16.2] min-h-0 rounded-[5px] p-2 overflow-hidden bg-cat-cache/90 text-tile-foreground flex flex-col gap-0.5">
                <span class="text-xs font-semibold truncate inline-flex items-center gap-1.5">
                  <SafetyBadge variant="dot" level="care" />
                  Local\Packages
                </span>
                <span class="num text-[11px]">16,2 GB</span>
              </div>

              <div class="flex-[12.3] min-h-0 rounded-[5px] p-2 overflow-hidden bg-cat-cache/80 text-tile-foreground flex flex-col gap-0.5">
                <span class="text-xs font-semibold truncate inline-flex items-center gap-1.5">
                  <SafetyBadge variant="dot" level="care" />
                  Roaming
                </span>
                <span class="num text-[11px]">12,3 GB</span>
              </div>

              <button
                type="button"
                class="flex-[9.6] min-h-0 text-left rounded-[5px] p-2 overflow-hidden bg-cat-cache text-tile-foreground flex items-start justify-between gap-1.5 hover:brightness-108 transition duration-150 cursor-pointer"
                :class="tileRing('tmp')"
                @click="scanStore.selectItem('tmp')"
              >
                <span class="flex flex-col gap-0.5 min-w-0">
                  <span class="text-xs font-semibold truncate inline-flex items-center gap-1.5">
                    <SafetyBadge variant="dot" level="safe" />
                    Temporales
                  </span>
                  <span class="num text-[11px]">9,6 GB</span>
                </span>
                <span class="text-[10px] font-semibold px-1.5 py-0.5 rounded-full bg-background text-safe shrink-0">
                  Limpiable
                </span>
              </button>
            </div>
          </div>

          <!-- Row 2: Proyectos + Descargas -->
          <div class="flex-[63] min-h-0 flex gap-[3px]">
            <div class="flex-[34] min-w-0 rounded-sm p-[3px] flex flex-col gap-[3px] bg-surface-2 border border-border">
              <div class="text-[11px] px-1.5 py-0.5 flex justify-between gap-1.5 text-text-secondary whitespace-nowrap">
                <span class="inline-flex items-center gap-1.5 truncate">
                  <SafetyBadge variant="dot" level="care" />
                  Proyectos
                </span>
                <span class="num">34,0 GB</span>
              </div>

              <div class="flex-1 min-h-0 flex gap-[3px]">
                <button
                  type="button"
                  class="flex-[21.4] min-w-0 text-left rounded-[5px] p-2 overflow-hidden bg-cat-dev text-tile-foreground flex flex-col gap-1 hover:brightness-108 transition duration-150 cursor-pointer"
                  :class="tileRing('nm')"
                  @click="scanStore.selectItem('nm')"
                >
                  <span class="text-xs font-semibold truncate inline-flex items-center gap-1.5">
                    <SafetyBadge variant="dot" level="safe" />
                    node_modules
                  </span>
                  <span class="num text-[11px]">21,4 GB</span>
                  <span class="self-start text-[10px] font-semibold px-1.5 py-0.5 rounded-full bg-background text-safe">
                    Limpiable
                  </span>
                </button>

                <div class="flex-[12.6] min-w-0 rounded-[5px] p-2 overflow-hidden bg-cat-dev/80 text-tile-foreground flex flex-col gap-0.5">
                  <span class="text-xs font-semibold truncate inline-flex items-center gap-1.5">
                    <SafetyBadge variant="dot" level="care" />
                    Código y .git
                  </span>
                  <span class="num text-[11px]">12,6 GB</span>
                </div>
              </div>
            </div>

            <button
              type="button"
              class="flex-[29.3] min-w-0 text-left rounded-sm p-2.5 overflow-hidden bg-cat-archive text-tile-foreground flex flex-col gap-0.5 hover:brightness-108 transition duration-150 cursor-pointer"
              :class="tileRing('dl')"
              @click="scanStore.selectItem('dl')"
            >
              <span class="text-[13px] font-semibold inline-flex items-center gap-1.5 truncate">
                <SafetyBadge variant="dot" level="care" />
                Descargas
              </span>
              <span class="num text-xs">29,3 GB</span>
            </button>
          </div>

          <!-- Row 3: Imágenes + Documentos + Otros -->
          <div class="flex-[33] min-h-0 flex gap-[3px]">
            <div class="flex-[18] min-w-0 rounded-sm p-2 overflow-hidden bg-cat-image text-tile-foreground flex flex-col gap-0.5">
              <span class="text-xs font-semibold inline-flex items-center gap-1.5 truncate">
                <SafetyBadge variant="dot" level="care" />
                Imágenes
              </span>
              <span class="num text-[11px]">18,0 GB</span>
            </div>

            <div class="flex-[9] min-w-0 rounded-sm p-2 overflow-hidden bg-cat-docs text-tile-foreground flex flex-col gap-0.5">
              <span class="text-xs font-semibold inline-flex items-center gap-1.5 truncate">
                <SafetyBadge variant="dot" level="care" />
                Documentos
              </span>
              <span class="num text-[11px]">9,0 GB</span>
            </div>

            <div class="flex-[6] min-w-0 rounded-sm p-2 overflow-hidden bg-cat-other text-tile-foreground flex flex-col gap-0.5">
              <span class="text-xs font-semibold inline-flex items-center gap-1.5 truncate">
                <SafetyBadge variant="dot" level="care" />
                Otros
              </span>
              <span class="num text-[11px]">6 GB</span>
            </div>
          </div>
        </div>
      </div>
    </div>

    <!-- SteamLibrary -->
    <div class="absolute p-[3px] left-[38.2%] top-0 w-[36.2%] h-[55.8%]">
      <div class="h-full bg-card border border-border rounded-[9px] p-1 flex flex-col gap-1">
        <div class="flex justify-between gap-2 px-1.5 py-0.5 text-[11px] text-text-secondary whitespace-nowrap">
          <span class="inline-flex items-center gap-1.5">
            <SafetyBadge variant="dot" level="care" />
            SteamLibrary
          </span>
          <span class="num">96 GB</span>
        </div>

        <div class="flex-1 min-h-0 flex gap-[3px]">
          <button
            type="button"
            class="flex-[71] min-w-0 text-left rounded-sm p-2.5 overflow-hidden bg-cat-games text-tile-foreground flex flex-col gap-0.5 hover:brightness-108 transition duration-150 cursor-pointer"
            :class="tileRing('cp')"
            @click="scanStore.selectItem('cp')"
          >
            <span class="text-sm font-semibold inline-flex items-center gap-1.5 truncate">
              <SafetyBadge variant="dot" level="care" />
              Cyberpunk 2077
            </span>
            <span class="num text-xs">71,0 GB</span>
            <span class="text-[11px] mt-1 opacity-80">Sin jugar hace 5 meses</span>
          </button>

          <div class="flex-[25] min-w-0 flex flex-col gap-[3px]">
            <div class="flex-[13] min-h-0 rounded-sm p-2 overflow-hidden bg-cat-games/85 text-tile-foreground flex flex-col gap-0.5">
              <span class="text-xs font-semibold truncate inline-flex items-center gap-1.5">
                <SafetyBadge variant="dot" level="care" />
                Otros juegos
              </span>
              <span class="num text-[11px]">13,0 GB</span>
            </div>
            <div class="flex-[12] min-h-0 rounded-sm p-2 overflow-hidden bg-cat-games/70 text-tile-foreground flex flex-col gap-0.5">
              <span class="text-xs font-semibold truncate inline-flex items-center gap-1.5">
                <SafetyBadge variant="dot" level="care" />
                Hades II
              </span>
              <span class="num text-[11px]">12,0 GB</span>
            </div>
          </div>
        </div>
      </div>
    </div>

    <!-- Program Files -->
    <div class="absolute p-[3px] left-[74.4%] top-0 w-[25.6%] h-[55.8%]">
      <div class="h-full bg-card border border-border rounded-[9px] p-1 flex flex-col gap-1">
        <div class="flex justify-between gap-2 px-1.5 py-0.5 text-[11px] text-text-secondary whitespace-nowrap">
          <span class="inline-flex items-center gap-1.5">
            <SafetyBadge variant="dot" level="danger" />
            Program Files
          </span>
          <span class="num">68 GB</span>
        </div>

        <div class="flex-1 min-h-0 flex flex-col gap-[3px]">
          <div class="flex-[35] min-h-0 flex gap-[3px]">
            <div class="flex-[21] min-w-0 rounded-sm p-2 overflow-hidden bg-cat-apps text-tile-foreground flex flex-col gap-0.5">
              <span class="text-xs font-semibold inline-flex items-center gap-1.5 truncate">
                <SafetyBadge variant="dot" level="danger" />
                Adobe
              </span>
              <span class="num text-[11px]">21,0 GB</span>
            </div>
            <div class="flex-[14] min-w-0 rounded-sm p-2 overflow-hidden bg-cat-apps/85 text-tile-foreground flex flex-col gap-0.5">
              <span class="text-xs font-semibold inline-flex items-center gap-1.5 truncate">
                <SafetyBadge variant="dot" level="danger" />
                JetBrains
              </span>
              <span class="num text-[11px]">14,0 GB</span>
            </div>
          </div>

          <div class="flex-[33] min-h-0 flex gap-[3px]">
            <div class="flex-[10] min-w-0 rounded-sm p-1.5 overflow-hidden bg-cat-apps/90 text-tile-foreground flex flex-col gap-0.5">
              <span class="text-[11px] font-semibold truncate inline-flex items-center gap-1">
                <SafetyBadge variant="dot" level="danger" />
                Otros
              </span>
              <span class="num text-[10px]">10 GB</span>
            </div>
            <div class="flex-[9] min-w-0 rounded-sm p-1.5 overflow-hidden bg-cat-apps/75 text-tile-foreground flex flex-col gap-0.5">
              <span class="text-[11px] font-semibold truncate inline-flex items-center gap-1">
                <SafetyBadge variant="dot" level="danger" />
                Office
              </span>
              <span class="num text-[10px]">9 GB</span>
            </div>
            <div class="flex-[8] min-w-0 rounded-sm p-1.5 overflow-hidden bg-cat-apps/85 text-tile-foreground flex flex-col gap-0.5">
              <span class="text-[11px] font-semibold truncate inline-flex items-center gap-1">
                <SafetyBadge variant="dot" level="danger" />
                Docker
              </span>
              <span class="num text-[10px]">8 GB</span>
            </div>
            <div class="flex-[6] min-w-0 rounded-sm p-1.5 overflow-hidden bg-cat-apps/70 text-tile-foreground flex flex-col gap-0.5">
              <span class="text-[11px] font-semibold truncate inline-flex items-center gap-1">
                <SafetyBadge variant="dot" level="danger" />
                NVIDIA
              </span>
              <span class="num text-[10px]">6 GB</span>
            </div>
          </div>
        </div>
      </div>
    </div>

    <!-- Bottom right tiles: Windows, Program Files (x86), ProgramData, pagefile, hiberfil, Otros -->
    <div class="absolute p-[3px] left-[38.2%] top-[55.8%] w-[19.5%] h-[44.2%]">
      <button
        type="button"
        class="w-full h-full text-left rounded-[9px] p-2.5 overflow-hidden bg-cat-system text-tile-foreground flex flex-col gap-0.5 hover:brightness-108 transition duration-150 cursor-pointer"
        :class="tileRing('win')"
        @click="scanStore.selectItem('win')"
      >
        <span class="inline-flex items-center gap-1.5 text-[13px] font-semibold truncate">
          <Lock class="size-3 shrink-0" :stroke-width="1.8" />
          <SafetyBadge variant="dot" level="danger" />
          Windows
        </span>
        <span class="num text-xs">41,0 GB</span>
      </button>
    </div>

    <div class="absolute p-[3px] left-[57.7%] top-[55.8%] w-[11.4%] h-[44.2%]">
      <div class="h-full rounded-[9px] p-2 overflow-hidden bg-cat-apps/85 text-tile-foreground flex flex-col gap-0.5">
        <span class="text-xs font-semibold inline-flex items-center gap-1.5 truncate">
          <SafetyBadge variant="dot" level="danger" />
          Program Files (x86)
        </span>
        <span class="num text-[11px]">24 GB</span>
      </div>
    </div>

    <div class="absolute p-[3px] left-[69.1%] top-[55.8%] w-[10.5%] h-[44.2%]">
      <div class="h-full rounded-[9px] p-2 overflow-hidden bg-cat-apps/75 text-tile-foreground flex flex-col gap-0.5">
        <span class="text-xs font-semibold inline-flex items-center gap-1.5 truncate">
          <SafetyBadge variant="dot" level="danger" />
          ProgramData
        </span>
        <span class="num text-[11px]">22 GB</span>
      </div>
    </div>

    <div class="absolute p-[3px] left-[79.6%] top-[55.8%] w-[7.6%] h-[44.2%]">
      <div class="h-full rounded-[9px] p-1.5 overflow-hidden bg-cat-system/85 text-tile-foreground flex flex-col gap-0.5">
        <span class="text-[11px] font-semibold truncate inline-flex items-center gap-1">
          <SafetyBadge variant="dot" level="danger" />
          pagefile
        </span>
        <span class="num text-[10px]">16 GB</span>
      </div>
    </div>

    <div class="absolute p-[3px] left-[87.2%] top-[55.8%] w-[6.1%] h-[44.2%]">
      <div class="h-full rounded-[9px] p-1.5 overflow-hidden bg-cat-system/75 text-tile-foreground flex flex-col gap-0.5">
        <span class="text-[11px] font-semibold truncate inline-flex items-center gap-1">
          <SafetyBadge variant="dot" level="danger" />
          hiberfil
        </span>
        <span class="num text-[10px]">12,8</span>
      </div>
    </div>

    <div class="absolute p-[3px] left-[93.3%] top-[55.8%] w-[6.7%] h-[44.2%]">
      <div class="h-full rounded-[9px] p-1.5 overflow-hidden bg-cat-other text-tile-foreground flex flex-col gap-0.5">
        <span class="text-[11px] font-semibold truncate inline-flex items-center gap-1">
          <SafetyBadge variant="dot" level="care" />
          Otros
        </span>
        <span class="num text-[10px]">14 GB</span>
      </div>
    </div>
  </div>
</template>
