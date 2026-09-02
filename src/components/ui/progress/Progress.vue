<script setup>
import { computed } from 'vue'
import { ProgressRoot as RekaProgressRoot, ProgressIndicator } from 'reka-ui'
import { cn } from '@/lib/utils'

const props = defineProps({
  class: {
    type: String,
    default: '',
  },
  modelValue: {
    type: Number,
    default: 0,
  },
  max: {
    type: Number,
    default: 100,
  },
})

const emit = defineEmits(['update:modelValue'])

const classes = computed(() =>
  cn(
    'relative h-4 w-full overflow-hidden rounded-full bg-secondary',
    props.class
  )
)
</script>

<template>
  <RekaProgressRoot
    :class="classes"
    :model-value="modelValue"
    :max="max"
    @update:model-value="emit('update:modelValue', $event)"
  >
    <ProgressIndicator
      class="h-full w-full flex-1 bg-primary transition-all"
      :style="{ transform: `translateX(-${100 - (100 * (modelValue / max))}%)` }"
    />
  </RekaProgressRoot>
</template>
