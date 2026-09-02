<template>
  <FullscreenDialog
    :model-value="modelValue"
    :title="t('translate.title')"
    custom-class="translate-dialog"
    :header-title="t('translate.title')"
    header-subtitle=""
    :show-header-actions="false"
    :show-window-controls="true"
    :confirm-text="t('translate.confirm')"
    :show-cancel-button="false"
    :show-footer="false"
    @update:model-value="handleClose"
    @confirm="handleClose"
  >
    <div class="translate-content">
      <DualPanelLayout>
        <template #left>
          <div class="panel-section">
            <div class="section-label">{{ t('translate.original') }}</div>
            <Textarea
              v-model="sourceText"
              :placeholder="t('translate.originalPlaceholder')"
              class="translate-textarea"
            />
          </div>
        </template>

        <template #right>
          <div class="panel-section">
            <div class="section-label">
              <span>{{ t('translate.result') }}</span>
              <Button
                v-if="targetText"
                size="sm"
                @click="handleCopy"
              >
                {{ t('translate.copy') }}
              </Button>
            </div>
            <Textarea
              v-model="targetText"
              readonly
              :placeholder="t('translate.resultPlaceholder')"
              class="translate-textarea"
            />
          </div>
        </template>
      </DualPanelLayout>

      <div class="translate-actions">
        <Button @click="handleTranslate">{{ t('translate.title') }}</Button>
        <Button variant="outline" @click="handleClear">{{ t('translate.clear') }}</Button>
      </div>
    </div>
  </FullscreenDialog>
</template>

<script setup>
import { ref, watch, onUnmounted } from 'vue'
import { Button } from '@/components/ui/button'
import { Textarea } from '@/components/ui/textarea'
import FullscreenDialog from '../common/FullscreenDialog.vue'
import DualPanelLayout from '../common/DualPanelLayout.vue'
import { useWindowResize } from '../../composables/useWindowResize'
import { useI18n } from '../../i18n'
import logger from '../../utils/logger.js'

const { t } = useI18n()

const props = defineProps({
  modelValue: {
    type: Boolean,
    default: false
  }
})

const emit = defineEmits(['update:modelValue'])

const { enterToolMode, exitToolMode } = useWindowResize()

const sourceText = ref('')
const targetText = ref('')

watch(() => props.modelValue, async (newVal) => {
  if (newVal) {
    await enterToolMode()
  } else {
    await exitToolMode()
  }
})

const handleClose = async () => {
  await exitToolMode()
  emit('update:modelValue', false)
}
onUnmounted(() => { exitToolMode() })

const handleTranslate = () => {
  targetText.value = t('translate.developing')
}

const handleClear = () => {
  sourceText.value = ''
  targetText.value = ''
}

const handleCopy = async () => {
  if (!targetText.value) return

  try {
    await navigator.clipboard.writeText(targetText.value)
  } catch (e) {
    logger.error('Copy failed:', e)
  }
}
</script>

<style scoped>
.translate-content {
  display: flex;
  flex-direction: column;
  gap: var(--spacing-md);
  padding: var(--spacing-lg-m);
  height: 100%;
  min-height: 0;
  overflow: hidden;
}

.panel-section {
  display: flex;
  flex-direction: column;
  gap: var(--spacing-sm);
  height: 100%;
  min-height: 0;
}

.section-label {
  display: flex;
  justify-content: space-between;
  align-items: center;
  font-weight: var(--font-weight-semibold);
  color: var(--text-primary);
  font-size: var(--font-size-base);
}

.translate-actions {
  display: flex;
  gap: var(--spacing-md);
  justify-content: center;
  flex-shrink: 0;
}

.translate-textarea {
  /* 输入框自适应：撑满所在面板的剩余空间 */
  flex: 1;
  min-height: 0;
  resize: none;
}
</style>
