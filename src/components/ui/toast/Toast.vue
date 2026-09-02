<script setup>
import { computed, ref, onMounted, onUnmounted } from 'vue'
import { CheckCircle2, AlertTriangle, XCircle, Info, X } from 'lucide-vue-next'
import { cn } from '@/lib/utils'

const props = defineProps({
  id: {
    type: [String, Number],
    required: true,
  },
  message: {
    type: String,
    default: '',
  },
  type: {
    type: String,
    default: 'info',
    validator: (value) => ['success', 'warning', 'error', 'info'].includes(value),
  },
  duration: {
    type: Number,
    default: 3000,
  },
  actionLabel: { type: String, default: '' },
  onAction: { type: Function, default: null },
})

const emit = defineEmits(['dismiss'])

const visible = ref(false)
const progressWidth = ref(100)
let timer = null
let progressTimer = null
let dismissTimer = null

const iconMap = {
  success: CheckCircle2,
  warning: AlertTriangle,
  error: XCircle,
  info: Info,
}

const iconColorMap = {
  success: 'toast-icon-success',
  warning: 'toast-icon-warning',
  error: 'toast-icon-error',
  info: 'toast-icon-info',
}

const progressBarColorMap = {
  success: 'toast-bar-success',
  warning: 'toast-bar-warning',
  error: 'toast-bar-error',
  info: 'toast-bar-info',
}

const IconComponent = computed(() => iconMap[props.type])
const iconColor = computed(() => iconColorMap[props.type])
const progressBarColor = computed(() => progressBarColorMap[props.type])

const toastClasses = computed(() =>
  cn(
    'pointer-events-auto relative flex w-64 items-start gap-3 rounded-lg border bg-background p-3 shadow-lg transition-all duration-300',
    visible.value
      ? 'translate-x-0 opacity-100'
      : 'translate-x-full opacity-0'
  )
)

function startTimer() {
  if (props.duration <= 0) return

  const startTime = Date.now()
  const totalDuration = props.duration

  progressTimer = setInterval(() => {
    const elapsed = Date.now() - startTime
    const remaining = Math.max(0, 1 - elapsed / totalDuration)
    progressWidth.value = remaining * 100
  }, 50)

  timer = setTimeout(() => {
    dismiss()
  }, totalDuration)
}

function dismiss() {
  visible.value = false
  // 保存句柄以便卸载时清理，避免在卸载后仍触发 emit
  dismissTimer = setTimeout(() => {
    dismissTimer = null
    emit('dismiss', props.id)
  }, 300)
}
function runAction() {
  props.onAction?.()
  dismiss()
}

function onMouseEnter() {
  if (timer) {
    clearTimeout(timer)
    timer = null
  }
  if (progressTimer) {
    clearInterval(progressTimer)
    progressTimer = null
  }
}

function onMouseLeave() {
  startTimer()
}

onMounted(() => {
  requestAnimationFrame(() => {
    visible.value = true
  })
  startTimer()
})

onUnmounted(() => {
  if (timer) clearTimeout(timer)
  if (progressTimer) clearInterval(progressTimer)
  if (dismissTimer) clearTimeout(dismissTimer)
})
</script>

<template>
  <div
    :class="toastClasses"
    @mouseenter="onMouseEnter"
    @mouseleave="onMouseLeave"
  >
    <component
      :is="IconComponent"
      :class="cn('h-4 w-4 shrink-0 mt-0.5', iconColor)"
    />
    <div class="flex-1 min-w-0">
      <p class="text-xs text-foreground">{{ message }}</p>
      <button v-if="actionLabel" class="mt-1 text-xs font-medium text-primary hover:underline" @click="runAction">{{ actionLabel }}</button>
    </div>
    <button
      class="shrink-0 rounded-sm opacity-70 hover:opacity-100 focus:outline-none"
      @click="dismiss"
    >
      <X class="h-3 w-3" />
    </button>
    <!-- Progress bar -->
    <div
      v-if="duration > 0"
      class="absolute bottom-0 left-0 right-0 h-1 overflow-hidden rounded-b-lg"
    >
      <div
        :class="cn('h-full transition-all duration-100 ease-linear', progressBarColor)"
        :style="{ width: `${progressWidth}%` }"
      />
    </div>
  </div>
</template>
