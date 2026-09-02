<template>
  <div class="dialog-footer">
    <div class="footer-left">
      <slot name="left">
        <span v-if="hint" class="footer-hint">{{ hint }}</span>
      </slot>
    </div>
    <div class="footer-right">
      <slot name="right">
        <Button v-if="showCancel" @click="handleCancel" :size="buttonSize === 'large' ? 'lg' : buttonSize === 'small' ? 'sm' : 'default'" variant="outline">
          {{ cancelText }}
        </Button>
        <Button 
          v-if="showConfirm" 
          @click="handleConfirm" 
          :size="buttonSize === 'large' ? 'lg' : buttonSize === 'small' ? 'sm' : 'default'"
          :disabled="confirmLoading"
        >
          <component v-if="confirmIcon" :is="confirmIcon" class="w-4 h-4" />
          <span v-if="confirmLoading" class="i-lucide-loader-2 w-4 h-4 animate-spin" />
          {{ confirmText }}
        </Button>
      </slot>
    </div>
  </div>
</template>

<script setup>
import { Button } from '@/components/ui/button'

const props = defineProps({
  hint: {
    type: String,
    default: ''
  },
  showCancel: {
    type: Boolean,
    default: true
  },
  showConfirm: {
    type: Boolean,
    default: true
  },
  cancelText: {
    type: String,
    default: '取消'
  },
  confirmText: {
    type: String,
    default: '确定'
  },
  confirmIcon: {
    type: [Object, String, Function],
    default: null
  },
  buttonSize: {
    type: String,
    default: 'large'
  },
  confirmLoading: {
    type: Boolean,
    default: false
  }
})

const emit = defineEmits(['cancel', 'confirm'])

const handleCancel = () => {
  emit('cancel')
}

const handleConfirm = () => {
  emit('confirm')
}
</script>

<style scoped>
.dialog-footer {
  display: flex;
  align-items: center;
  justify-content: space-between;
  width: 100%;
  padding: 0 var(--spacing-xl);
}

.footer-left {
  display: flex;
  align-items: center;
}

.footer-hint {
  font-size: var(--font-size-md);
  color: var(--text-muted);
  background: var(--active-overlay-color);
  padding: var(--spacing-xs-m) var(--spacing-md);
  border-radius: var(--border-radius-medium);
}

.footer-right {
  display: flex;
  align-items: center;
  gap: var(--spacing-md);
}
</style>
