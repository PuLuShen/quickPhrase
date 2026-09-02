<script setup>
import { DialogOverlay as RekaDialogOverlay } from 'reka-ui'

const props = defineProps({
  class: {
    type: String,
    default: '',
  },
})
</script>

<template>
  <RekaDialogOverlay :class="props.class">
    <slot />
  </RekaDialogOverlay>
</template>
