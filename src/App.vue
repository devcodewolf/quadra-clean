<script setup lang="ts">
import { RouterView } from "vue-router";
import TitleBar from "@/components/TitleBar.vue";
</script>

<template>
  <div class="h-screen flex flex-col bg-background text-foreground overflow-hidden">
    <TitleBar />
    <div class="flex-1 min-h-0 flex flex-col overflow-hidden">
      <RouterView />
    </div>
  </div>
</template>
