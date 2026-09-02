<template>
  <FullscreenDialog
    :model-value="modelValue"
    :title="t('scratchpad.title')"
    custom-class="scratchpad-dialog"
    :header-title="t('scratchpad.title')"
    header-subtitle=""
    :show-header-actions="false"
    :show-window-controls="true"
    :show-cancel-button="false"
    :show-footer="false"
    @update:model-value="handleClose"
  >
    <div class="scratchpad-content">
      <Textarea
        ref="textareaRef"
        v-model="textContent"
        class="scratchpad-textarea"
        :placeholder="t('scratchpad.placeholder')"
        spellcheck="false"
      />
    </div>
  </FullscreenDialog>
</template>

<script setup>
import { ref, watch, nextTick, onUnmounted } from 'vue'
import { Textarea } from '@/components/ui/textarea'
import FullscreenDialog from './common/FullscreenDialog.vue'
import { useWindowResize } from '../composables/useWindowResize.js'
import { useI18n } from '../i18n'

const props = defineProps({ modelValue: { type: Boolean, default: false } })
const emit = defineEmits(['update:modelValue'])
const { t } = useI18n()
const { enterToolMode, exitToolMode } = useWindowResize()
const textContent = ref('')
const textareaRef = ref(null)
const STORAGE_KEY = 'quick_phrase_scratchpad'
let saveTimer = null

const loadContent = () => {
  try { textContent.value = localStorage.getItem(STORAGE_KEY) || '' } catch { /* ignore */ }
}

const saveContent = () => {
  clearTimeout(saveTimer)
  saveTimer = null
  try { localStorage.setItem(STORAGE_KEY, textContent.value) } catch { /* ignore */ }
}

watch(textContent, () => {
  clearTimeout(saveTimer)
  saveTimer = setTimeout(saveContent, 500)
})

watch(() => props.modelValue, async (opened) => {
  if (opened) {
    loadContent()
    await enterToolMode()
    await nextTick()
    textareaRef.value?.$el?.focus?.()
  } else {
    saveContent()
    await exitToolMode()
  }
})

const handleClose = async () => {
  saveContent()
  await exitToolMode()
  emit('update:modelValue', false)
}

onUnmounted(() => {
  saveContent()
  exitToolMode()
})
</script>

<style scoped>
.scratchpad-content {
  height: 100%;
  min-height: 0;
  padding: var(--spacing-md);
}

.scratchpad-textarea {
  width: 100%;
  height: 100%;
  min-height: 0;
  resize: none;
  font-family: var(--font-mono);
  font-size: var(--font-size-md);
  line-height: var(--line-height-relaxed);
}
</style>
