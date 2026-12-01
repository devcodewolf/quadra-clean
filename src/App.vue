<script setup lang="ts">
import { ref } from "vue";
import TitleBar from "@/components/TitleBar.vue";
import { Button } from "@/components/ui/button";

const isDark = ref(document.documentElement.classList.contains("dark"));

function toggleTheme(): void {
  isDark.value = !isDark.value;
  document.documentElement.classList.toggle("dark", isDark.value);
}
</script>

<template>
  <div class="h-screen flex flex-col bg-background text-foreground overflow-hidden">
    <TitleBar />
    <main class="flex-1 flex items-center justify-center p-8 overflow-auto">
      <section class="w-full max-w-md rounded-xl border border-border bg-card p-6 space-y-4">
        <div class="space-y-1">
          <p class="text-[11px] font-semibold uppercase tracking-[0.08em] text-muted-foreground">
            Fase 1 · Paso 1.1
          </p>
          <h1 class="font-display text-2xl font-semibold tracking-tight">Quadra</h1>
          <p class="text-sm text-text-secondary">
            Ventana sin marco y barra de título propia listas.
          </p>
        </div>

        <Button @click="toggleTheme">
          Cambiar a tema {{ isDark ? "claro (crema)" : "oscuro" }}
        </Button>
      </section>
    </main>
  </div>
</template>
