<script setup lang="ts">
import { ref } from "vue";
import { Button } from "@/components/ui/button";

const isDark = ref(document.documentElement.classList.contains("dark"));

function toggleTheme(): void {
  isDark.value = !isDark.value;
  document.documentElement.classList.toggle("dark", isDark.value);
}
</script>

<template>
  <main class="min-h-screen bg-background text-foreground flex items-center justify-center p-8">
    <section class="w-full max-w-md rounded-xl border border-border bg-card p-6 space-y-4">
      <div class="space-y-1">
        <p class="text-[11px] font-semibold uppercase tracking-[0.08em] text-muted-foreground">
          Fase 0 · Paso 0.5
        </p>
        <h1 class="font-display text-2xl font-semibold tracking-tight">Quadra</h1>
        <p class="text-sm text-text-secondary">
          Tailwind CSS 4, shadcn-vue y fuentes locales listos.
        </p>
      </div>

      <div class="rounded-lg bg-surface-2 px-3 py-2 flex items-center justify-between text-xs">
        <span class="text-muted-foreground">C:\Users\raul</span>
        <span class="num font-medium text-foreground">148.4 GB</span>
      </div>

      <div class="flex gap-2">
        <span class="rounded-md bg-safe-soft px-2.5 py-1 text-xs font-medium text-safe">Sí</span>
        <span class="rounded-md bg-care-soft px-2.5 py-1 text-xs font-medium text-care">Con cuidado</span>
        <span class="rounded-md bg-danger-soft px-2.5 py-1 text-xs font-medium text-danger">No</span>
      </div>

      <div class="flex gap-2">
        <Button @click="toggleTheme">
          Cambiar a tema {{ isDark ? "claro (crema)" : "oscuro" }}
        </Button>
      </div>
    </section>
  </main>
</template>
