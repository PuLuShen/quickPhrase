<script setup>
import { computed } from 'vue'
import { CheckboxRoot as RekaCheckboxRoot, CheckboxIndicator } from 'reka-ui'
import { Check } from 'lucide-vue-next'
import { cn } from '@/lib/utils'

const props = defineProps({
  class: {
    type: String,
    default: '',
  },
  modelValue: {
    type: [Boolean, String],
    default: undefined,
  },
  checked: {
    type: [Boolean, String],
    default: undefined,
  },
  defaultChecked: {
    type: Boolean,
    default: false,
  },
  disabled: {
    type: Boolean,
    default: false,
  },
  id: {
    type: String,
    default: undefined,
  },
})

const emit = defineEmits(['update:modelValue', 'update:checked'])

const classes = computed(() =>
  cn(
    'peer h-4 w-4 shrink-0 rounded-sm border border-primary ring-offset-background focus-visible:outline-none focus-visible:ring-2 focus-visible:ring-ring focus-visible:ring-offset-2 disabled:cursor-not-allowed disabled:opacity-50 data-[state=checked]:bg-primary data-[state=checked]:text-primary-foreground',
    props.class
  )
)
</script>

<template>
  <RekaCheckboxRoot
    :class="classes"
    :model-value="modelValue"
    :checked="checked"
    :default-checked="defaultChecked"
    :disabled="disabled"
    :id="id"
    @update:model-value="emit('update:modelValue', $event)"
    @update:checked="emit('update:checked', $event)"
  >
    <CheckboxIndicator class="flex items-center justify-center text-current">
      <Check class="h-4 w-4" />
    </CheckboxIndicator>
  </RekaCheckboxRoot>
</template>
