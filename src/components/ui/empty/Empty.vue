<script setup>
import { computed } from 'vue'
import { Inbox } from 'lucide-vue-next'
import { cn } from '@/lib/utils'

const props = defineProps({
  description: {
    type: String,
    default: '暂无数据',
  },
  iconSize: {
    type: Number,
    default: 48,
  },
  icon: {
    type: Object,
    default: null,
  },
  class: {
    type: String,
    default: '',
  },
})

const containerClasses = computed(() =>
  cn('flex flex-col items-center justify-center py-8 px-4', props.class)
)
</script>

<template>
  <div :class="containerClasses">
    <component
      :is="icon || Inbox"
      :size="iconSize"
      class="text-muted-foreground/50 mb-3"
      :stroke-width="1.5"
    />
    <p class="text-sm text-muted-foreground mb-4">{{ description }}</p>
    <div v-if="$slots.action" class="flex gap-2">
      <slot name="action" />
    </div>
  </div>
</template>
