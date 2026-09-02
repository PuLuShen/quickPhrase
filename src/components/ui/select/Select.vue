<script setup>
import { SelectRoot } from 'reka-ui'

const props = defineProps({
  modelValue: {
    type: [String, Array],
    default: undefined,
  },
  defaultValue: {
    type: [String, Array],
    default: undefined,
  },
  multiple: {
    type: Boolean,
    default: false,
  },
  open: {
    type: Boolean,
    default: undefined,
  },
  defaultOpen: {
    type: Boolean,
    default: false,
  },
  disabled: {
    type: Boolean,
    default: false,
  },
  required: {
    type: Boolean,
    default: false,
  },
  name: {
    type: String,
    default: undefined,
  },
  dir: {
    type: String,
    default: undefined,
  },
})

const emit = defineEmits(['update:modelValue', 'update:open'])
</script>

<template>
  <SelectRoot
    :model-value="modelValue"
    :default-value="defaultValue"
    :multiple="multiple"
    :open="open"
    :default-open="defaultOpen"
    :disabled="disabled"
    :required="required"
    :name="name"
    :dir="dir"
    @update:model-value="emit('update:modelValue', $event)"
    @update:open="emit('update:open', $event)"
  >
    <slot />
  </SelectRoot>
</template>
