<script setup>
import { computed } from 'vue'
import { Separator as RekaSeparator } from 'reka-ui'
import { cn } from '@/lib/utils'

const props = defineProps({
  class: {
    type: String,
    default: '',
  },
  orientation: {
    type: String,
    default: 'horizontal',
  },
  decorative: {
    type: Boolean,
    default: true,
  },
})

const classes = computed(() =>
  cn(
    'shrink-0 bg-border',
    props.orientation === 'horizontal' ? 'h-[1px] w-full' : 'h-full w-[1px]',
    props.class
  )
)
</script>

<template>
  <RekaSeparator
    :class="classes"
    :orientation="orientation"
    :decorative="decorative"
  />
</template>
