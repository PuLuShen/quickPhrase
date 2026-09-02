<template>
  <FullscreenDialog
    :model-value="modelValue"
    :title="t('batchEdit.title')"
    custom-class="batch-edit-dialog"
    :header-title="t('batchEdit.headerTitle')"
    :header-subtitle="t('batchEdit.headerSubtitle')"
    :show-add-button="false"
    :footer-hint="t('batchEdit.phraseCount', { count: phraseEditors.length })"
    :show-cancel-button="false"
    :confirm-text="t('batchEdit.saveChanges')"
    :confirm-icon="Check"
    :show-expanded-panel="showExpandedPanel"
    @update:model-value="handleClose"
    @confirm="handleSave"
  >
    <template #headerActions>
      <Button @click="handleDynamicPhraseClick">
        {{ t('phrase.insertDynamicPhrase') }}
      </Button>
    </template>

    <PhraseEditorList
      v-if="phraseEditors.length > 0"
      ref="phraseEditorListRef"
      v-model:editors="phraseEditors"
      :categories="categories"
      :phrases="phrases"
      :default-collapsed="true"
      :show-add-button="false"
      :sortable="false"
      @delete="handlePhraseDelete"
      @add="addPhraseEditor"
    />

    <div class="empty-state" v-else>
      <Empty :description="t('batchEdit.emptyData')">
        <Button @click="addPhraseEditor">{{ t('batchEdit.addPhrase') }}</Button>
      </Empty>
    </div>

    <template #expandedPanel>
      <DynamicVariablePanel
        v-if="showExpandedPanel"
        @select="handleDynamicVariableSelect"
      />
    </template>
  </FullscreenDialog>
</template>

<script setup>
import { ref, watch } from 'vue'
import { invoke } from '@tauri-apps/api/core'
import { useToast } from '@/components/ui/toast'
import { Check } from 'lucide-vue-next'
import { Button } from '@/components/ui/button'
import { Empty } from '@/components/ui/empty'
import FullscreenDialog from '../common/FullscreenDialog.vue'
import PhraseEditorList from '../PhraseEditorList.vue'
import DynamicVariablePanel from '../DynamicVariablePanel.vue'
import { validatePhrase, getErrorSummary } from '../../utils/validation'
import { normalizePhraseData, createEmptyPhraseData } from '../../utils/phraseDataConverter'
import { handleInvokeError } from '../../utils/errorHandler.js'
import { getContentText } from '../../utils/phraseActions.js'
import { useWindowResize } from '../../composables/useWindowResize.js'
import { useI18n } from '../../i18n'
import { isTauri } from '../../utils/env.js'

const { t } = useI18n()
const toast = useToast()
const { expandWindow, restoreWindow } = useWindowResize()

const props = defineProps({
  modelValue: {
    type: Boolean,
    default: false
  },
  phrases: {
    type: Array,
    default: () => []
  },
  selectedCategoryId: {
    type: String,
    default: ''
  },
  categories: {
    type: Array,
    default: () => []
  }
})

const emit = defineEmits(['update:modelValue', 'phrase-updated', 'phrase-added'])

// TODO M46：convertToBackendFormat 与 usePhrase.js 中的实现重复，
// 后续应提取到 utils/phraseActions.js 或 utils/phraseDataConverter.js 中统一管理。
const convertToBackendFormat = (content) => {
  if (Array.isArray(content)) {
    return content.map(item => {
      if (typeof item === 'string') {
        return item
      }
      if (typeof item === 'object' && item !== null) {
        return {
          text: item.text || '',
          after_execute_phrase_id: item.afterExecutePhraseId || item.after_execute_phrase_id || null,
          after_execute_delay: item.afterExecuteDelay || item.after_execute_delay || 100
        }
      }
      return ''
    })
  }
  return [content]
}

const phraseEditors = ref([])
const phraseEditorListRef = ref(null)
const showExpandedPanel = ref(false)

watch(() => props.modelValue, (newVal) => {
  if (newVal) {
    if (props.phrases && props.phrases.length > 0) {
      phraseEditors.value = props.phrases.map(p => normalizePhraseData(p, { includeId: true }))
    } else {
      phraseEditors.value = [createEmptyPhraseData(props.selectedCategoryId)]
    }
  }
})

const handlePhraseDelete = (index) => {
  if (phraseEditors.value.length > 1) {
    phraseEditors.value.splice(index, 1)
  }
}

const handleClose = () => {
  phraseEditors.value = []
  showExpandedPanel.value = false
  restoreWindow()
  emit('update:modelValue', false)
}

const addPhraseEditor = () => {
  phraseEditors.value.push(createEmptyPhraseData(props.selectedCategoryId))
}

// 点击"插入动态短语"按钮
const handleDynamicPhraseClick = async () => {
  if (showExpandedPanel.value) {
    // 如果已经展开，则关闭
    showExpandedPanel.value = false
    restoreWindow()
  } else {
    // 展开面板
    showExpandedPanel.value = true
    await expandWindow(2)
  }
}

// 处理动态变量选择
const handleDynamicVariableSelect = (variable) => {
  // 获取 PhraseEditorList 引用
  const listRef = phraseEditorListRef.value
  if (!listRef) {
    toast.warning(t('phrase.selectTargetFirst'))
    return
  }

  // 调用 PhraseEditorList 的 insertDynamicVariable 方法
  const success = listRef.insertDynamicVariable(variable)

  if (!success) {
    toast.warning(t('phrase.selectTargetFirst'))
  }
}

const handleSave = async () => {
  const validationResults = phraseEditors.value.map((phrase, index) => {
    const result = validatePhrase(phrase)
    return {
      index,
      phrase,
      validation: result
    }
  })

  const invalidPhrases = validationResults.filter(r => !r.validation.valid)
  const validPhrases = validationResults.filter(r => r.validation.valid).map(r => r.phrase)

  if (invalidPhrases.length > 0) {
    const errors = invalidPhrases.map(r => {
      const errorMessages = r.validation.errors.join('、')
      return phraseEditors.value.length === 1
        ? errorMessages
        : t('batchEdit.phraseError', { index: r.index + 1, errors: errorMessages })
    })
    const errorSummary = getErrorSummary(errors)

    toast.warning(t('batchEdit.foundInvalidPhrases', { count: invalidPhrases.length, summary: errorSummary }))

    if (validPhrases.length === 0) {
      toast.error(t('batchEdit.noValidPhrases'))
      return
    }
  }

  let updateCount = 0
  let addCount = 0
  const errors = []

  for (const phrase of validPhrases) {
    const contentArray = convertToBackendFormat(phrase.content)

    if (isTauri) {
      try {
        if (phrase.id) {
          const success = await invoke('update_phrase', {
            phraseId: phrase.id,
            name: phrase.name,
            content: contentArray,
            categoryIds: phrase.categoryIds,
            hidden: phrase.hidden,
            phraseType: phrase.type,
            defaultOutputIndex: phrase.defaultOutputIndex ?? -1,
            afterExecutePhraseId: phrase.afterExecutePhraseId ?? '',
            afterExecuteDelay: phrase.afterExecuteDelay
          })
          if (success) {
            emit('phrase-updated', phrase)
            updateCount++
          } else {
            errors.push(t('batchEdit.phraseUpdateFailed', { name: phrase.name }))
          }
        } else {
          const result = await invoke('add_phrase', {
            name: phrase.name,
            content: contentArray,
            categoryIds: phrase.categoryIds && phrase.categoryIds.length > 0
              ? phrase.categoryIds
              : (props.selectedCategoryId ? [props.selectedCategoryId] : []),
            hidden: phrase.hidden,
            phraseType: phrase.type,
            defaultOutputIndex: phrase.defaultOutputIndex ?? -1,
            afterExecutePhraseId: phrase.afterExecutePhraseId ?? '',
            afterExecuteDelay: phrase.afterExecuteDelay
          })
          if (result) {
            emit('phrase-added', result)
            addCount++
          } else {
            errors.push(t('batchEdit.phraseAddFailed', { name: phrase.name }))
          }
        }
      } catch (error) {
        handleInvokeError(error, t('batchEdit.savePhrase', { name: phrase.name }), { showMessage: false })
        errors.push(t('batchEdit.phraseErrorWithMessage', { name: phrase.name, message: error.message || error }))
      }
    }
  }

  // 排序功能已从批量编辑中摘除，由独立的 PhraseSortDialog 负责
  // （见 src/components/dialogs/PhraseSortDialog.vue 与 PhrasePanel 的排序按钮）

  if (updateCount > 0 || addCount > 0) {
    let message = t('batchEdit.saveSuccess', { updateCount, addCount })
    if (invalidPhrases.length > 0) {
      message += t('batchEdit.skipInvalid', { count: invalidPhrases.length })
    }
    toast.success(message)

    if (errors.length > 0) {
      setTimeout(() => {
        toast.warning(t('batchEdit.partialFailure', { summary: getErrorSummary(errors) }))
      }, 1000)
    }

    handleClose()
  } else {
    toast.error(t('batchEdit.saveFailNoPhrase'))
  }
}
</script>

<style scoped>
.empty-state {
  display: flex;
  align-items: center;
  justify-content: center;
  min-height: 300px;
}
</style>
