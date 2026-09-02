<script setup>
import { computed } from 'vue'
import { PopoverPortal, PopoverContent as RekaPopoverContent, PopoverArrow } from 'reka-ui'
import { cn } from '@/lib/utils'

defineOptions({
  inheritAttrs: false
})

const props = defineProps({
  class: {
    type: String,
    default: '',
  },
  sideOffset: {
    type: Number,
    default: 4,
  },
  side: {
    type: String,
    default: undefined,
  },
  align: {
    type: String,
    default: undefined,
  },
})

const emit = defineEmits(['escapeKeyDown', 'pointerDownOutside', 'interactOutside', 'closeAutoFocus', 'openAutoFocus'])

const classes = computed(() =>
  cn(
    'z-50 w-72 rounded-md border bg-popover p-4 text-popover-foreground shadow-md outline-none data-[state=open]:animate-in data-[state=closed]:animate-out data-[state=closed]:fade-out-0 data-[state=open]:fade-in-0 data-[state=closed]:zoom-out-95 data-[state=open]:zoom-in-95 data-[side=bottom]:slide-in-from-top-2 data-[side=left]:slide-in-from-right-2 data-[side=right]:slide-in-from-left-2 data-[side=top]:slide-in-from-bottom-2',
    props.class
  )
)
</script>

<template>
  <PopoverPortal>
    <RekaPopoverContent
      v-bind="$attrs"
      :class="classes"
      :side-offset="sideOffset"
      :side="side"
      :align="align"
      @escape-key-down="emit('escapeKeyDown', $event)"
      @pointer-down-outside="emit('pointerDownOutside', $event)"
      @interact-outside="emit('interactOutside', $event)"
      @close-auto-focus="emit('closeAutoFocus', $event)"
      @open-auto-focus="emit('openAutoFocus', $event)"
    >
      <slot />
    </RekaPopoverContent>
  </PopoverPortal>
</template>
