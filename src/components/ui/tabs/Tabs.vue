<script setup>
import { TabsRoot } from 'reka-ui'

const props = defineProps({
  modelValue: {
    type: String,
    default: undefined,
  },
  defaultValue: {
    type: String,
    default: undefined,
  },
  dir: {
    type: String,
    default: undefined,
  },
  orientation: {
    type: String,
    default: undefined,
  },
})

const emit = defineEmits(['update:modelValue'])
</script>

<template>
  <TabsRoot
    :model-value="modelValue"
    :default-value="defaultValue"
    :dir="dir"
    :orientation="orientation"
    @update:model-value="emit('update:modelValue', $event)"
  >
    <slot />
  </TabsRoot>
</template>
