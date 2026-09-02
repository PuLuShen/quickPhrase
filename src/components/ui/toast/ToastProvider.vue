<script setup>
import { ref } from 'vue'
import Toast from './Toast.vue'

const toasts = ref([])
let nextId = 0

function addToast(options) {
  const id = nextId++
  toasts.value.push({
    id,
    message: options.message || '',
    type: options.type || 'info',
    duration: options.duration ?? 3000,
    actionLabel: options.actionLabel || '',
    onAction: options.onAction || null,
  })
  return id
}

function dismissToast(id) {
  const index = toasts.value.findIndex((t) => t.id === id)
  if (index > -1) {
    toasts.value.splice(index, 1)
  }
}

defineExpose({
  addToast,
  dismissToast,
})
</script>

<template>
  <Teleport to="body">
    <div class="fixed top-4 left-4 z-[100] flex flex-col gap-2 pointer-events-none">
      <TransitionGroup name="toast">
        <Toast
          v-for="toast in toasts"
          :key="toast.id"
          :id="toast.id"
          :message="toast.message"
          :type="toast.type"
          :duration="toast.duration"
          :action-label="toast.actionLabel"
          :on-action="toast.onAction"
          @dismiss="dismissToast"
        />
      </TransitionGroup>
    </div>
  </Teleport>
</template>

<style scoped>
.toast-enter-active {
  transition: opacity var(--transition-slow), transform var(--transition-slow);
}
.toast-leave-active {
  transition: opacity var(--transition-slow), transform var(--transition-slow);
}
.toast-enter-from {
  opacity: 0;
  transform: translateX(-100%);
}
.toast-leave-to {
  opacity: 0;
  transform: translateX(-100%);
}
.toast-move {
  transition: transform var(--transition-slow);
}
</style>
