<script setup>
import { inject, onMounted, onUnmounted, computed } from 'vue'
import { cn } from '@/lib/utils'

const props = defineProps({
  label: {
    type: String,
    default: '',
  },
  span: {
    type: Number,
    default: 1,
  },
  class: {
    type: String,
    default: '',
  },
})

const descriptions = inject('descriptions', null)

const item = { span: computed(() => props.span) }

onMounted(() => {
  if (descriptions) {
    descriptions.registerItem(item)
  }
})

onUnmounted(() => {
  if (descriptions) {
    descriptions.unregisterItem(item)
  }
})

const isBorder = computed(() => descriptions?.border.value ?? true)
const column = computed(() => descriptions?.column.value ?? 2)

const labelClasses = computed(() =>
  cn(
    'px-3 py-2 text-sm font-medium text-muted-foreground whitespace-nowrap',
    isBorder.value ? 'border border-border bg-muted/50' : '',
    props.class
  )
)

const contentClasses = computed(() =>
  cn(
    'px-3 py-2 text-sm text-foreground',
    isBorder.value ? 'border border-border' : '',
    props.class
  )
)

const labelStyle = computed(() => ({
  width: `${100 / (column.value * 2)}%`,
}))

const contentStyle = computed(() => ({
  width: `${(props.span * 100) / (column.value * 2) * 2}%`,
}))
</script>

<template>
  <tr>
    <td
      :class="labelClasses"
      :style="labelStyle"
    >
      {{ label }}
    </td>
    <td
      :class="contentClasses"
      :colspan="span * 2 - 1"
    >
      <slot />
    </td>
  </tr>
</template>
