<script setup lang="ts">
import { RouterLink } from "vue-router";
</script>

<template>
  <main class="flex-1 p-8 flex flex-col gap-4">
    <h1 class="font-display text-2xl font-semibold">Inicio</h1>
    <div class="flex gap-3">
      <RouterLink to="/scan" class="text-sm text-primary hover:underline">Ir a Escaneo</RouterLink>
      <RouterLink to="/cleanup" class="text-sm text-primary hover:underline">Ir a Revisión</RouterLink>
    </div>
  </main>
</template>
