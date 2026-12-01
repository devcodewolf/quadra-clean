<script setup lang="ts">
import { Lock } from "@lucide/vue";
import SafetyBadge from "@/components/SafetyBadge.vue";
import { useScanStore } from "@/stores/scan";

const scanStore = useScanStore();

function tileRing(id: string): string {
  if (scanStore.selectedItemId !== id) return "";
  return "ring-[3px] ring-inset ring-foreground outline outline-2 -outline-offset-[5px] outline-background brightness-105";
}
</script>

<template>
  <div class="relative w-full h-[540px] rounded-xl bg-background border border-muted-foreground/45 overflow-hidden select-none">
    <!-- Users\Raul (38.2% x 100%) -->
    <div class="absolute p-[3px] left-0 top-0 w-[38.2%] h-full">
      <div class="h-full bg-card border border-muted-foreground/45 rounded-[9px] p-1 flex flex-col gap-1">
        <div class="flex justify-between gap-2 px-1.5 py-0.5 text-[11px] text-text-secondary whitespace-nowrap">
          <span class="truncate">Users\Raul</span>
          <span class="num shrink-0">182 GB</span>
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
              <span class="text-sm font-semibold flex items-center gap-1 min-w-0 w-full">
                <SafetyBadge variant="dot" level="care" />
                <span class="truncate">Vídeos</span>
              </span>
              <span class="num text-xs">48,2 GB</span>
            </button>

            <div
              class="flex-[38] min-w-0 rounded-sm p-[3px] flex flex-col gap-[3px] bg-surface-2 border border-muted-foreground/45"
              :class="tileRing('app')"
            >
              <button
                type="button"
                class="text-left text-[11px] px-1.5 py-0.5 flex justify-between items-center gap-1.5 text-text-secondary whitespace-nowrap hover:text-foreground cursor-pointer"
                @click="scanStore.selectItem('app')"
              >
                <span class="flex items-center gap-1 min-w-0">
                  <SafetyBadge variant="dot" level="care" />
                  <span class="truncate">AppData</span>
                </span>
                <span class="num shrink-0">38,1 GB</span>
              </button>

              <div class="flex-[16.2] min-h-0 rounded-[5px] p-2 overflow-hidden bg-cat-cache/90 text-tile-foreground flex flex-col gap-0.5">
                <span class="text-xs font-semibold flex items-center gap-1 min-w-0">
                  <SafetyBadge variant="dot" level="care" />
                  <span class="truncate">Local\Packages</span>
                </span>
                <span class="num text-[11px]">16,2 GB</span>
              </div>

              <div class="flex-[12.3] min-h-0 rounded-[5px] p-2 overflow-hidden bg-cat-cache/80 text-tile-foreground flex flex-col gap-0.5">
                <span class="text-xs font-semibold flex items-center gap-1 min-w-0">
                  <SafetyBadge variant="dot" level="care" />
                  <span class="truncate">Roaming</span>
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
                  <span class="text-xs font-semibold flex items-center gap-1 min-w-0">
                    <SafetyBadge variant="dot" level="safe" />
                    <span class="truncate">Temporales</span>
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
            <div class="flex-[34] min-w-0 rounded-sm p-[3px] flex flex-col gap-[3px] bg-surface-2 border border-muted-foreground/45">
              <div class="text-[11px] px-1.5 py-0.5 flex justify-between items-center gap-1.5 text-text-secondary whitespace-nowrap">
                <span class="flex items-center gap-1 min-w-0">
                  <SafetyBadge variant="dot" level="care" />
                  <span class="truncate">Proyectos</span>
                </span>
                <span class="num shrink-0">34,0 GB</span>
              </div>

              <div class="flex-1 min-h-0 flex gap-[3px]">
                <button
                  type="button"
                  class="flex-[21.4] min-w-0 text-left rounded-[5px] p-2 overflow-hidden bg-cat-dev text-tile-foreground flex flex-col gap-1 hover:brightness-108 transition duration-150 cursor-pointer"
                  :class="tileRing('nm')"
                  @click="scanStore.selectItem('nm')"
                >
                  <span class="text-xs font-semibold flex items-center gap-1 min-w-0 w-full">
                    <SafetyBadge variant="dot" level="safe" />
                    <span class="truncate">node_modules</span>
                  </span>
                  <span class="num text-[11px]">21,4 GB</span>
                  <span class="self-start text-[10px] font-semibold px-1.5 py-0.5 rounded-full bg-background text-safe">
                    Limpiable
                  </span>
                </button>

                <div class="flex-[12.6] min-w-0 rounded-[5px] p-2 overflow-hidden bg-cat-dev/80 text-tile-foreground flex flex-col gap-0.5">
                  <span class="text-xs font-semibold flex items-center gap-1 min-w-0">
                    <SafetyBadge variant="dot" level="care" />
                    <span class="truncate">Código y .git</span>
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
              <span class="text-[13px] font-semibold flex items-center gap-1 min-w-0 w-full">
                <SafetyBadge variant="dot" level="care" />
                <span class="truncate">Descargas</span>
              </span>
              <span class="num text-xs">29,3 GB</span>
            </button>
          </div>

          <!-- Row 3: Imágenes + Documentos + Otros -->
          <div class="flex-[33] min-h-0 flex gap-[3px]">
            <div class="flex-[18] min-w-0 rounded-sm p-2 overflow-hidden bg-cat-image text-tile-foreground flex flex-col gap-0.5">
              <span class="text-xs font-semibold flex items-center gap-1 min-w-0">
                <SafetyBadge variant="dot" level="care" />
                <span class="truncate">Imágenes</span>
              </span>
              <span class="num text-[11px]">18,0 GB</span>
            </div>

            <div class="flex-[9] min-w-0 rounded-sm p-2 overflow-hidden bg-cat-docs text-tile-foreground flex flex-col gap-0.5">
              <span class="text-xs font-semibold flex items-center gap-1 min-w-0">
                <SafetyBadge variant="dot" level="care" />
                <span class="truncate">Documentos</span>
              </span>
              <span class="num text-[11px]">9,0 GB</span>
            </div>

            <div class="flex-[6] min-w-0 rounded-sm p-2 overflow-hidden bg-cat-other text-tile-foreground flex flex-col gap-0.5">
              <span class="text-xs font-semibold flex items-center gap-1 min-w-0">
                <SafetyBadge variant="dot" level="care" />
                <span class="truncate">Otros</span>
              </span>
              <span class="num text-[11px]">6 GB</span>
            </div>
          </div>
        </div>
      </div>
    </div>

    <!-- SteamLibrary -->
    <div class="absolute p-[3px] left-[38.2%] top-0 w-[36.2%] h-[55.8%]">
      <div class="h-full bg-card border border-muted-foreground/45 rounded-[9px] p-1 flex flex-col gap-1">
        <div class="flex justify-between items-center gap-2 px-1.5 py-0.5 text-[11px] text-text-secondary whitespace-nowrap">
          <span class="flex items-center gap-1 min-w-0">
            <SafetyBadge variant="dot" level="care" />
            <span class="truncate">SteamLibrary</span>
          </span>
          <span class="num shrink-0">96 GB</span>
        </div>

        <div class="flex-1 min-h-0 flex gap-[3px]">
          <button
            type="button"
            class="flex-[71] min-w-0 text-left rounded-sm p-2.5 overflow-hidden bg-cat-games text-tile-foreground flex flex-col gap-0.5 hover:brightness-108 transition duration-150 cursor-pointer"
            :class="tileRing('cp')"
            @click="scanStore.selectItem('cp')"
          >
            <span class="text-sm font-semibold flex items-center gap-1 min-w-0 w-full">
              <SafetyBadge variant="dot" level="care" />
              <span class="truncate">Cyberpunk 2077</span>
            </span>
            <span class="num text-xs">71,0 GB</span>
            <span class="text-[11px] mt-1 opacity-80">Sin jugar hace 5 meses</span>
          </button>

          <div class="flex-[25] min-w-0 flex flex-col gap-[3px]">
            <div class="flex-[13] min-h-0 rounded-sm p-2 overflow-hidden bg-cat-games/85 text-tile-foreground flex flex-col gap-0.5">
              <span class="text-xs font-semibold flex items-center gap-1 min-w-0">
                <SafetyBadge variant="dot" level="care" />
                <span class="truncate">Otros juegos</span>
              </span>
              <span class="num text-[11px]">13,0 GB</span>
            </div>
            <div class="flex-[12] min-h-0 rounded-sm p-2 overflow-hidden bg-cat-games/70 text-tile-foreground flex flex-col gap-0.5">
              <span class="text-xs font-semibold flex items-center gap-1 min-w-0">
                <SafetyBadge variant="dot" level="care" />
                <span class="truncate">Hades II</span>
              </span>
              <span class="num text-[11px]">12,0 GB</span>
            </div>
          </div>
        </div>
      </div>
    </div>

    <!-- Program Files -->
    <div class="absolute p-[3px] left-[74.4%] top-0 w-[25.6%] h-[55.8%]">
      <div class="h-full bg-card border border-muted-foreground/45 rounded-[9px] p-1 flex flex-col gap-1">
        <div class="flex justify-between items-center gap-2 px-1.5 py-0.5 text-[11px] text-text-secondary whitespace-nowrap">
          <span class="flex items-center gap-1 min-w-0">
            <SafetyBadge variant="dot" level="danger" />
            <span class="truncate">Program Files</span>
          </span>
          <span class="num shrink-0">68 GB</span>
        </div>

        <div class="flex-1 min-h-0 flex flex-col gap-[3px]">
          <div class="flex-[35] min-h-0 flex gap-[3px]">
            <div class="flex-[21] min-w-0 rounded-sm p-2 overflow-hidden bg-cat-apps text-tile-foreground flex flex-col gap-0.5">
              <span class="text-xs font-semibold flex items-center gap-1 min-w-0">
                <SafetyBadge variant="dot" level="danger" />
                <span class="truncate">Adobe</span>
              </span>
              <span class="num text-[11px]">21,0 GB</span>
            </div>
            <div class="flex-[14] min-w-0 rounded-sm p-2 overflow-hidden bg-cat-apps/85 text-tile-foreground flex flex-col gap-0.5">
              <span class="text-xs font-semibold flex items-center gap-1 min-w-0">
                <SafetyBadge variant="dot" level="danger" />
                <span class="truncate">JetBrains</span>
              </span>
              <span class="num text-[11px]">14,0 GB</span>
            </div>
          </div>

          <div class="flex-[33] min-h-0 flex gap-[3px]">
            <div class="flex-[10] min-w-0 rounded-sm p-1.5 overflow-hidden bg-cat-apps/90 text-tile-foreground flex flex-col gap-0.5">
              <span class="text-[11px] font-semibold flex items-center gap-1 min-w-0">
                <SafetyBadge variant="dot" level="danger" />
                <span class="truncate">Otros</span>
              </span>
              <span class="num text-[10px]">10 GB</span>
            </div>
            <div class="flex-[9] min-w-0 rounded-sm p-1.5 overflow-hidden bg-cat-apps/75 text-tile-foreground flex flex-col gap-0.5">
              <span class="text-[11px] font-semibold flex items-center gap-1 min-w-0">
                <SafetyBadge variant="dot" level="danger" />
                <span class="truncate">Office</span>
              </span>
              <span class="num text-[10px]">9 GB</span>
            </div>
            <div class="flex-[8] min-w-0 rounded-sm p-1.5 overflow-hidden bg-cat-apps/85 text-tile-foreground flex flex-col gap-0.5">
              <span class="text-[11px] font-semibold flex items-center gap-1 min-w-0">
                <SafetyBadge variant="dot" level="danger" />
                <span class="truncate">Docker</span>
              </span>
              <span class="num text-[10px]">8 GB</span>
            </div>
            <div class="flex-[6] min-w-0 rounded-sm p-1.5 overflow-hidden bg-cat-apps/70 text-tile-foreground flex flex-col gap-0.5">
              <span class="text-[11px] font-semibold flex items-center gap-1 min-w-0">
                <SafetyBadge variant="dot" level="danger" />
                <span class="truncate">NVIDIA</span>
              </span>
              <span class="num text-[10px]">6 GB</span>
            </div>
          </div>
        </div>
      </div>
    </div>

    <!-- Bottom right tiles -->
    <div class="absolute p-[3px] left-[38.2%] top-[55.8%] w-[19.5%] h-[44.2%]">
      <button
        type="button"
        class="w-full h-full text-left rounded-[9px] p-2.5 overflow-hidden bg-cat-system text-tile-foreground flex flex-col gap-0.5 hover:brightness-108 transition duration-150 cursor-pointer"
        :class="tileRing('win')"
        @click="scanStore.selectItem('win')"
      >
        <span class="flex items-center gap-1 text-[13px] font-semibold min-w-0 w-full">
          <Lock class="size-3 shrink-0" :stroke-width="1.8" />
          <SafetyBadge variant="dot" level="danger" />
          <span class="truncate">Windows</span>
        </span>
        <span class="num text-xs">41,0 GB</span>
      </button>
    </div>

    <div class="absolute p-[3px] left-[57.7%] top-[55.8%] w-[11.4%] h-[44.2%]">
      <div class="h-full rounded-[9px] p-2 overflow-hidden bg-cat-apps/85 text-tile-foreground flex flex-col gap-0.5">
        <span class="text-xs font-semibold flex items-center gap-1 min-w-0">
          <SafetyBadge variant="dot" level="danger" />
          <span class="truncate">Program Files (x86)</span>
        </span>
        <span class="num text-[11px]">24 GB</span>
      </div>
    </div>

    <div class="absolute p-[3px] left-[69.1%] top-[55.8%] w-[10.5%] h-[44.2%]">
      <div class="h-full rounded-[9px] p-2 overflow-hidden bg-cat-apps/75 text-tile-foreground flex flex-col gap-0.5">
        <span class="text-xs font-semibold flex items-center gap-1 min-w-0">
          <SafetyBadge variant="dot" level="danger" />
          <span class="truncate">ProgramData</span>
        </span>
        <span class="num text-[11px]">22 GB</span>
      </div>
    </div>

    <div class="absolute p-[3px] left-[79.6%] top-[55.8%] w-[7.6%] h-[44.2%]">
      <div class="h-full rounded-[9px] p-1.5 overflow-hidden bg-cat-system/85 text-tile-foreground flex flex-col gap-0.5">
        <span class="text-[11px] font-semibold flex items-center gap-1 min-w-0">
          <SafetyBadge variant="dot" level="danger" />
          <span class="truncate">pagefile</span>
        </span>
        <span class="num text-[10px]">16 GB</span>
      </div>
    </div>

    <div class="absolute p-[3px] left-[87.2%] top-[55.8%] w-[6.1%] h-[44.2%]">
      <div class="h-full rounded-[9px] p-1.5 overflow-hidden bg-cat-system/75 text-tile-foreground flex flex-col gap-0.5">
        <span class="text-[11px] font-semibold flex items-center gap-1 min-w-0">
          <SafetyBadge variant="dot" level="danger" />
          <span class="truncate">hiberfil</span>
        </span>
        <span class="num text-[10px]">12,8</span>
      </div>
    </div>

    <div class="absolute p-[3px] left-[93.3%] top-[55.8%] w-[6.7%] h-[44.2%]">
      <div class="h-full rounded-[9px] p-1.5 overflow-hidden bg-cat-other text-tile-foreground flex flex-col gap-0.5">
        <span class="text-[11px] font-semibold flex items-center gap-1 min-w-0">
          <SafetyBadge variant="dot" level="care" />
          <span class="truncate">Otros</span>
        </span>
        <span class="num text-[10px]">14 GB</span>
      </div>
    </div>
  </div>
</template>
