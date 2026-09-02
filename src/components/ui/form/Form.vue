<script setup>
import { computed } from 'vue'
import { cn } from '@/lib/utils'

const props = defineProps({
  class: {
    type: String,
    default: '',
  },
})

const emit = defineEmits(['submit'])

const classes = computed(() =>
  cn('space-y-6', props.class)
)

function onSubmit(event) {
  event.preventDefault()
  emit('submit', event)
}
</script>

<template>
  <form :class="classes" @submit="onSubmit">
    <slot />
  </form>
</template>
