<script setup>
import { provide, ref, computed } from 'vue'
import { cn } from '@/lib/utils'

const props = defineProps({
  title: {
    type: String,
    default: '',
  },
  column: {
    type: Number,
    default: 2,
  },
  border: {
    type: Boolean,
    default: true,
  },
  class: {
    type: String,
    default: '',
  },
})

const items = ref([])

function registerItem(item) {
  items.value.push(item)
}

function unregisterItem(item) {
  const index = items.value.indexOf(item)
  if (index > -1) {
    items.value.splice(index, 1)
  }
}

provide('descriptions', {
  column: computed(() => props.column),
  border: computed(() => props.border),
  registerItem,
  unregisterItem,
})

const wrapperClasses = computed(() =>
  cn('w-full', props.class)
)

const tableClasses = computed(() =>
  cn(
    'w-full text-sm',
    props.border ? 'border border-border' : ''
  )
)
</script>

<template>
  <div :class="wrapperClasses">
    <div
      v-if="title"
      class="mb-3 text-base font-semibold text-foreground"
    >
      {{ title }}
    </div>
    <table :class="tableClasses">
      <tbody>
        <slot />
      </tbody>
    </table>
  </div>
</template>
