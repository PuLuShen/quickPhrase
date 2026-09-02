<template>
  <Dialog :open="modelValue" @update:open="handleOpenChange">
    <DialogContent
      class="fixed inset-0 z-50 flex flex-col w-screen h-screen max-w-none translate-x-0 translate-y-0 p-0 rounded-none gap-0"
      :hide-close="!showClose"
      @escape-key-down="handleClose"
      @pointer-down-outside="handlePointerDownOutside"
    >
      <DialogTitle class="sr-only">{{ title }}</DialogTitle>
      <DialogDescription class="sr-only">{{ title }}</DialogDescription>
        
        <div class="fullscreen-dialog-content">
          <slot name="header">
            <DialogHeader
              v-if="showHeader"
              :title="headerTitle"
              :subtitle="headerSubtitle"
              :show-back-text="showBackText"
              :show-actions="showHeaderActions || showWindowControls"
              :show-add-button="showAddButton"
              :add-button-text="resolvedAddButtonText"
              @back="handleBack"
              @add="handleAdd"
            >
              <template #actions v-if="showWindowControls || $slots.headerActions">
                <div v-if="showWindowControls" class="window-controls">
                  <Button variant="ghost" size="sm" :title="t('windowControls.minimize')" @click="minimizeWindow"><Minus :size="15" /></Button>
                  <Button v-if="isToolMaximized" variant="ghost" size="sm" :title="t('windowControls.restore')" @click="restoreExpandedWindow"><PanelTop :size="15" /></Button>
                  <Button v-else variant="ghost" size="sm" :title="t('windowControls.maximize')" @click="maximizeWindow"><Maximize2 :size="15" /></Button>
                </div>
                <slot name="headerActions" />
              </template>
            </DialogHeader>
          </slot>
          
          <!-- 使用 DualPanelLayout 实现左右分栏 -->
          <DualPanelLayout v-if="showExpandedPanel" class="dialog-body" :class="bodyClass">
            <template #left>
              <slot />
            </template>
            <template #right>
              <slot name="expandedPanel" />
            </template>
          </DualPanelLayout>
          
          <!-- 原有的单栏布局 -->
          <div v-else class="dialog-body" :class="bodyClass">
            <slot />
          </div>
        </div>
        
        <div v-if="showFooter" class="dialog-footer-wrapper">
          <slot name="footer">
            <DialogFooter
              :hint="footerHint"
              :show-cancel="showCancelButton"
              :show-confirm="showConfirmButton"
              :cancel-text="resolvedCancelText"
              :confirm-text="resolvedConfirmText"
              :confirm-icon="confirmIcon"
              :button-size="buttonSize"
              :confirm-loading="confirmLoading"
              @cancel="handleCancel"
              @confirm="handleConfirm"
            >
              <template #left v-if="$slots.footerLeft">
                <slot name="footerLeft" />
              </template>
              <template #right v-if="$slots.footerRight">
                <slot name="footerRight" />
              </template>
            </DialogFooter>
          </slot>
        </div>
      </DialogContent>
  </Dialog>
</template>

<script setup>
import { computed } from 'vue'
import { Minus, Maximize2, PanelTop } from 'lucide-vue-next'
import { Button } from '@/components/ui/button'
import { useWindowResize } from '@/composables/useWindowResize'
import DialogHeader from './DialogHeader.vue'
import DialogFooter from './DialogFooter.vue'
import DualPanelLayout from './DualPanelLayout.vue'
import {
  Dialog,
  DialogContent,
  DialogTitle,
  DialogDescription,
} from '@/components/ui/dialog'
import { useI18n } from '@/i18n'

const { t } = useI18n()
const { minimizeWindow, maximizeWindow, restoreExpandedWindow, isToolMaximized } = useWindowResize()

const props = defineProps({
  // Dialog props
  modelValue: {
    type: Boolean,
    default: false
  },
  title: {
    type: String,
    default: ''
  },
  showClose: {
    type: Boolean,
    default: false
  },
  closeOnClickModal: {
    type: Boolean,
    default: false
  },
  customClass: {
    type: String,
    default: 'fullscreen-dialog'
  },
  
  // Header props
  showHeader: {
    type: Boolean,
    default: true
  },
  headerTitle: {
    type: String,
    default: ''
  },
  headerSubtitle: {
    type: String,
    default: ''
  },
  showBackText: {
    type: Boolean,
    default: true
  },
  showHeaderActions: {
    type: Boolean,
    default: true
  },
  showWindowControls: {
    type: Boolean,
    default: false
  },
  showAddButton: {
    type: Boolean,
    default: false
  },
  addButtonText: {
    type: String,
    default: ''
  },
  
  // Body props
  bodyClass: {
    type: String,
    default: ''
  },
  
  // Expanded Panel props
  showExpandedPanel: {
    type: Boolean,
    default: false
  },
  
  // Footer props
  showFooter: {
    type: Boolean,
    default: true
  },
  footerHint: {
    type: String,
    default: ''
  },
  showCancelButton: {
    type: Boolean,
    default: true
  },
  showConfirmButton: {
    type: Boolean,
    default: true
  },
  cancelText: {
    type: String,
    default: ''
  },
  confirmText: {
    type: String,
    default: ''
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

const emit = defineEmits(['update:modelValue', 'close', 'back', 'add', 'cancel', 'confirm'])

// 当父组件未传入对应文案时，回退到 i18n 默认文案（响应 locale 切换）
const resolvedAddButtonText = computed(() => props.addButtonText || t('common.add'))
const resolvedCancelText = computed(() => props.cancelText || t('common.cancel'))
const resolvedConfirmText = computed(() => props.confirmText || t('common.confirm'))

const handleOpenChange = (open) => {
  if (!open) {
    handleClose()
  }
}

const handleClose = () => {
  emit('update:modelValue', false)
  emit('close')
}

const handlePointerDownOutside = (event) => {
  if (!props.closeOnClickModal) {
    event.preventDefault()
  }
}

const handleBack = () => {
  emit('back')
  handleClose()
}

const handleAdd = () => {
  emit('add')
}

const handleCancel = () => {
  emit('cancel')
  handleClose()
}

const handleConfirm = () => {
  emit('confirm')
}
</script>

<style scoped>
.fullscreen-dialog-content {
  display: flex;
  flex-direction: column;
  flex: 1;
  width: 100%;
  background: var(--bg-color);
  min-height: 0;
}

.dialog-body {
  flex: 1;
  overflow-y: auto;
  padding: var(--spacing-xl);
  min-height: 0;
  overscroll-behavior: contain;
  width: 100%;
}

/* 全屏对话框 footer：覆盖全局 background 与内容区一致；border-top 已在全局定义 */
.dialog-footer {
  padding: var(--spacing-lg) var(--spacing-xl);
  background: var(--bg-color);
  flex-shrink: 0;
}

/* 双栏布局时的样式调整 */
.dialog-body:deep(.dual-panel-layout) {
  height: 100%;
}

/* 扩展面板分隔线样式增强 */
.dialog-body:deep(.panel-divider) {
  background: var(--border-color);
}

.dialog-footer-wrapper {
  flex-shrink: 0;
  padding: var(--spacing-md) var(--spacing-xl);
  background: var(--list-bg);
  border-top: 1px solid var(--border-color);
}
.window-controls { display: flex; align-items: center; gap: var(--spacing-2xs); }
</style>
