<script setup lang="ts">
import { ShieldAlert, ShieldCheck, ShieldQuestion } from "@lucide/vue";
import { SAFETY_META, type SafetyLevel } from "@/lib/colors";

interface Props {
  level: SafetyLevel;
  variant?: "dot" | "panel";
  label?: string;
  hint?: string;
}

const props = withDefaults(defineProps<Props>(), {
  variant: "panel",
  label: "",
  hint: "",
});

const levels: Array<{ key: SafetyLevel; title: string }> = [
  { key: "safe", title: "Sí" },
  { key: "care", title: "Con cuidado" },
  { key: "danger", title: "No" },
];
</script>

<template>
  <span
    v-if="props.variant === 'dot'"
    role="img"
    :aria-label="SAFETY_META[props.level].ariaLabel"
    :title="SAFETY_META[props.level].ariaLabel"
    class="inline-block size-2 m-[2px] rounded-full shrink-0 ring-2 ring-background"
    :class="SAFETY_META[props.level].dotClass"
  />

  <div v-else class="flex flex-col gap-2.5">
    <h3 class="text-[11px] font-semibold uppercase tracking-[0.08em] text-muted-foreground">
      ¿Es seguro borrarlo?
    </h3>

    <div
      role="img"
      :aria-label="props.label || SAFETY_META[props.level].ariaLabel"
      class="grid grid-cols-3 gap-1"
    >
      <span
        v-for="item in levels"
        :key="item.key"
        class="flex items-center justify-center text-center leading-tight py-2 px-1.5 rounded-md text-[13px] font-semibold transition-colors duration-150"
        :class="
          props.level === item.key
            ? [SAFETY_META[item.key].solidBgClass, 'text-background']
            : 'bg-surface-2 text-muted-foreground'
        "
      >
        {{ item.title }}
      </span>
    </div>

    <div
      class="p-3 rounded-xl flex flex-col gap-1"
      :class="SAFETY_META[props.level].softBgClass"
    >
      <span
        class="inline-flex items-center gap-1.5 text-[13px] font-semibold"
        :class="SAFETY_META[props.level].textClass"
      >
        <ShieldCheck v-if="props.level === 'safe'" class="size-3.5 shrink-0" :stroke-width="1.6" />
        <ShieldQuestion v-else-if="props.level === 'care'" class="size-3.5 shrink-0" :stroke-width="1.6" />
        <ShieldAlert v-else class="size-3.5 shrink-0" :stroke-width="1.6" />
        {{ props.label }}
      </span>
      <p class="text-xs leading-[1.45] text-text-secondary">
        {{ props.hint }}
      </p>
    </div>
  </div>
</template>
