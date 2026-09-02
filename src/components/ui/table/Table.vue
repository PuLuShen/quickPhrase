<script setup>
import { computed } from 'vue'
import { cn } from '@/lib/utils'

const props = defineProps({
  class: {
    type: String,
    default: '',
  },
})

const classes = computed(() =>
  cn('w-full caption-bottom text-sm', props.class)
)
</script>

<template>
  <table :class="classes">
    <slot />
  </table>
</template>
