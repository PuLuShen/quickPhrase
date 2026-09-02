<script setup>
import { computed } from 'vue'
import { Minus, Plus } from 'lucide-vue-next'
import { Button } from '@/components/ui/button'
import { Input } from '@/components/ui/input'
import { cn } from '@/lib/utils'

const props = defineProps({
  modelValue: {
    type: Number,
    default: 0,
  },
  min: {
    type: Number,
    default: 0,
  },
  max: {
    type: Number,
    default: Infinity,
  },
  step: {
    type: Number,
    default: 1,
  },
  disabled: {
    type: Boolean,
    default: false,
  },
  size: {
    type: String,
    default: 'default',
    validator: (value) => ['sm', 'default', 'lg'].includes(value),
  },
  class: {
    type: String,
    default: '',
  },
})

const emit = defineEmits(['update:modelValue', 'change'])

const sizeConfig = {
  sm: {
    wrapper: 'h-8',
    button: 'h-8 w-8',
    input: 'h-8 w-14 text-xs',
    icon: 14,
  },
  default: {
    wrapper: 'h-10',
    button: 'h-10 w-10',
    input: 'h-10 w-16 text-sm',
    icon: 16,
  },
  lg: {
    wrapper: 'h-11',
    button: 'h-11 w-11',
    input: 'h-11 w-20 text-base',
    icon: 18,
  },
}

const config = computed(() => sizeConfig[props.size] || sizeConfig.default)

const canDecrease = computed(() => !props.disabled && props.modelValue - props.step >= props.min)
const canIncrease = computed(() => !props.disabled && props.modelValue + props.step <= props.max)

const wrapperClasses = computed(() =>
  cn(
    'inline-flex items-center rounded-md border border-input',
    props.class
  )
)

function clampValue(value) {
  return Math.min(Math.max(value, props.min), props.max)
}

function decrease() {
  if (!canDecrease.value) return
  const newValue = clampValue(props.modelValue - props.step)
  emit('update:modelValue', newValue)
  emit('change', newValue)
}

function increase() {
  if (!canIncrease.value) return
  const newValue = clampValue(props.modelValue + props.step)
  emit('update:modelValue', newValue)
  emit('change', newValue)
}

function onInputChange(event) {
  const value = parseFloat(event.target.value)
  if (isNaN(value)) return
  const newValue = clampValue(Math.round(value * 1000) / 1000)
  emit('update:modelValue', newValue)
  emit('change', newValue)
}
</script>

<template>
  <div :class="wrapperClasses">
    <Button
      variant="outline"
      :size="props.size === 'sm' ? 'sm' : props.size === 'lg' ? 'lg' : 'icon'"
      :class="cn('rounded-l-md rounded-r-none border-0 border-r', config.button)"
      :disabled="!canDecrease"
      @click="decrease"
    >
      <Minus :size="config.icon" />
    </Button>
    <Input
      type="number"
      :model-value="props.modelValue"
      :disabled="props.disabled"
      :class="cn('rounded-none border-0 text-center', config.input)"
      :min="props.min"
      :max="props.max"
      :step="props.step"
      @update:model-value="onInputChange"
    />
    <Button
      variant="outline"
      :size="props.size === 'sm' ? 'sm' : props.size === 'lg' ? 'lg' : 'icon'"
      :class="cn('rounded-r-md rounded-l-none border-0 border-l', config.button)"
      :disabled="!canIncrease"
      @click="increase"
    >
      <Plus :size="config.icon" />
    </Button>
  </div>
</template>
