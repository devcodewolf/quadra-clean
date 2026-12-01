<script setup lang="ts">
import { RouterLink } from "vue-router";
</script>

<template>
  <main class="flex-1 p-8 flex flex-col gap-4">
    <h1 class="font-display text-2xl font-semibold">Escaneo</h1>
    <div class="flex gap-3">
      <RouterLink to="/" class="text-sm text-primary hover:underline">Volver a Inicio</RouterLink>
      <RouterLink to="/cleanup" class="text-sm text-primary hover:underline">Ir a Revisión</RouterLink>
    </div>
  </main>
</template>
