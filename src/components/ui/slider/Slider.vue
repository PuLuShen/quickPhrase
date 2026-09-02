<script setup>
import { computed } from 'vue'
import { SliderRoot as RekaSliderRoot, SliderTrack, SliderRange, SliderThumb, useForwardPropsEmits } from 'reka-ui'
import { cn } from '@/lib/utils'

const props = defineProps({
  class: {
    type: String,
    default: '',
  },
  modelValue: {
    type: Array,
    default: undefined,
  },
  defaultValue: {
    type: Array,
    default: () => [0],
  },
  min: {
    type: Number,
    default: 0,
  },
  max: {
    type: Number,
    default: 100,
  },
  step: {
    type: Number,
    default: 1,
  },
  disabled: {
    type: Boolean,
    default: false,
  },
  orientation: {
    type: String,
    default: 'horizontal',
  },
})

const emit = defineEmits(['update:modelValue'])

const forwarded = useForwardPropsEmits(props, emit)

const classes = computed(() =>
  cn(
    'relative flex w-full touch-none select-none items-center',
    props.orientation === 'vertical' && 'flex-col h-full w-2',
    props.class
  )
)
</script>

<template>
  <RekaSliderRoot
    v-slot="{ modelValue }"
    :class="classes"
    v-bind="forwarded"
  >
    <SliderTrack class="relative h-2 w-full grow overflow-hidden rounded-full bg-secondary">
      <SliderRange class="absolute h-full bg-primary" />
    </SliderTrack>
    <SliderThumb
      v-for="(_, index) in modelValue"
      :key="index"
      class="block h-5 w-5 rounded-full border-2 border-primary bg-background ring-offset-background transition-colors focus-visible:outline-none focus-visible:ring-2 focus-visible:ring-ring focus-visible:ring-offset-2 disabled:pointer-events-none disabled:opacity-50"
    />
  </RekaSliderRoot>
</template>
