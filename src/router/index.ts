import { createRouter, createWebHashHistory } from "vue-router";
import HomeView from "@/views/HomeView.vue";
import ScanView from "@/views/ScanView.vue";
import CleanupView from "@/views/CleanupView.vue";

export const router = createRouter({
  history: createWebHashHistory(),
  routes: [
    {
      path: "/",
      name: "home",
      component: HomeView,
    },
    {
      path: "/scan",
      name: "scan",
      component: ScanView,
    },
    {
      path: "/cleanup",
      name: "cleanup",
      component: CleanupView,
    },
  ],
});
