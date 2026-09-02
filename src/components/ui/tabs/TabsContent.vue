<script setup>
import { computed } from 'vue'
import { TabsContent as RekaTabsContent } from 'reka-ui'
import { cn } from '@/lib/utils'

const props = defineProps({
  class: {
    type: String,
    default: '',
  },
  value: {
    type: String,
    required: true,
  },
})

const classes = computed(() =>
  cn('mt-2 ring-offset-background focus-visible:outline-none focus-visible:ring-2 focus-visible:ring-ring focus-visible:ring-offset-2', props.class)
)
</script>

<template>
  <RekaTabsContent :class="classes" :value="value">
    <slot />
  </RekaTabsContent>
</template>
