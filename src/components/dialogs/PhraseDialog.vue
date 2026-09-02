<template>
  <FullscreenDialog
    :model-value="modelValue"
    :title="isEdit ? t('phrase.edit') : t('phrase.add')"
    custom-class="phrase-dialog"
    :header-title="isEdit ? t('phrase.edit') : t('phrase.add')"
    :header-subtitle="isEdit ? t('phrase.editSubtitle') : t('phrase.addSubtitle')"
    :show-add-button="false"
    :footer-hint="phraseEditors.length === 1 ? t('phrase.singlePhrase') : t('phrase.phraseCount', { count: phraseEditors.length })"
    :confirm-text="isEdit ? t('common.save') : t('common.add')"
    :confirm-icon="Check"
    :show-cancel-button="false"
    :show-expanded-panel="showExpandedPanel"
    @update:model-value="handleDialogClose"
    @confirm="handleConfirm"
  >
    <template #headerActions>
      <Button
        size="sm"
        @click="toggleDynamicPhrasePanel"
      >
        {{ showExpandedPanel ? t('phrase.closeDynamicPhrase') : t('phrase.insertDynamicPhrase') }}
      </Button>
    </template>

    <PhraseEditorList
      ref="phraseEditorListRef"
      v-model:editors="phraseEditors"
      :categories="categories"
      :phrases="phrases"
      :show-add-button="!isEdit"
      @delete="removePhraseEditor"
      @add="addPhraseEditor"
    />

    <div v-if="showQuotaHint" class="quota-hint">
      <Info class="h-4 w-4" />
      <span>{{ t('profile.permission.remaining') }}: {{ remainingQuota }}</span>
    </div>

    <template #expandedPanel>
      <DynamicVariablePanel
        ref="dynamicVariablePanelRef"
        @select="handleDynamicVariableSelect"
      />
    </template>
  </FullscreenDialog>
</template>

<script setup>
import { ref, watch, nextTick, onMounted, computed } from 'vue'
import { useToast } from '@/components/ui/toast'
import { Check, Info } from 'lucide-vue-next'
import { Button } from '@/components/ui/button'
import FullscreenDialog from '../common/FullscreenDialog.vue'
import PhraseEditorList from '../PhraseEditorList.vue'
import DynamicVariablePanel from '../DynamicVariablePanel.vue'
import { validatePhraseEditors, getErrorSummary } from '../../utils/validation'
import { normalizePhraseData, createEmptyPhraseData } from '../../utils/phraseDataConverter'
import { useWindowResize } from '../../composables/useWindowResize'
import { useI18n } from '../../i18n'
import { usePermission } from '../../composables/usePermission.js'
import logger from '../../utils/logger.js'

const { t } = useI18n()
const toast = useToast()
const { canAddPhrase, getPhraseLimit, hasPhraseLimit } = usePermission()
const { expandWindow, restoreWindow } = useWindowResize()

const props = defineProps({
  modelValue: {
    type: Boolean,
    default: false
  },
  isEdit: {
    type: Boolean,
    default: false
  },
  categories: {
    type: Array,
    default: () => []
  },
  initialData: {
    type: Object,
    default: () => ({})
  },
  phrases: {
    type: Array,
    default: () => []
  },
  phrasesCount: {
    type: Number,
    default: 0
  },
  defaultCategoryId: {
    type: [String, Number],
    default: null
  }
})

const emit = defineEmits(['update:modelValue', 'confirm'])

const phraseEditors = ref([createEmptyPhraseData()])
const isDataLoaded = ref(false)
const showExpandedPanel = ref(false)
const phraseEditorListRef = ref(null)
const dynamicVariablePanelRef = ref(null)

// 计算剩余配额
const remainingQuota = computed(() => {
  if (!hasPhraseLimit.value) return null
  const limit = getPhraseLimit()
  return limit - props.phrasesCount
})

// 是否显示配额提示
const showQuotaHint = computed(() => {
  return !props.isEdit && hasPhraseLimit.value && remainingQuota.value !== null
})

const initPhraseEditors = () => {
  if (props.isEdit && props.initialData && Object.keys(props.initialData).length > 0) {
    const normalized = normalizePhraseData(props.initialData, { includeId: false })
    phraseEditors.value = [normalized]
    isDataLoaded.value = true
  } else if (!props.isEdit) {
    phraseEditors.value = [createEmptyPhraseData(props.defaultCategoryId)]
    isDataLoaded.value = true
  }
}

onMounted(() => {
  if (props.modelValue) {
    initPhraseEditors()
  }
})

watch(() => props.modelValue, async (newVal) => {
  if (newVal) {
    isDataLoaded.value = false
    showExpandedPanel.value = false
    // 双重 nextTick：第一次确保 FullscreenDialog 的 DOM 完成渲染（v-if/v-show 切换），
    // 第二次确保内部 PhraseEditorList 子组件完成挂载，避免初始化时引用为空。
    await nextTick()
    await nextTick()
    initPhraseEditors()
  }
})

const addPhraseEditor = () => {
  phraseEditors.value.push(createEmptyPhraseData(props.defaultCategoryId))
}

const removePhraseEditor = (index) => {
  if (phraseEditors.value.length > 1) {
    phraseEditors.value.splice(index, 1)
  }
}

const toggleDynamicPhrasePanel = async () => {
  if (showExpandedPanel.value) {
    showExpandedPanel.value = false
    await restoreWindow()
  } else {
    showExpandedPanel.value = true
    await expandWindow(2)
  }
}

const handleDynamicVariableSelect = (variable) => {
  if (phraseEditorListRef.value) {
    const inserted = phraseEditorListRef.value.insertDynamicVariable(variable)
    if (!inserted) {
      toast.warning(t('phrase.selectTargetFirst'))
    }
  }
}

const handleDialogClose = async (value) => {
  if (!value && showExpandedPanel.value) {
    await restoreWindow()
    showExpandedPanel.value = false
  }
  emit('update:modelValue', value)
}

const handleConfirm = () => {
  // 直接从卡片组件读取最新数据，避免响应式传播延迟导致验证失败
  // 注意：空数组 [] 是 truthy，需要显式判断长度
  const directEditors = phraseEditorListRef.value?.getEditorsData()
  const latestEditors = (directEditors && directEditors.length > 0) ? directEditors : phraseEditors.value
  logger.info('[PhraseDialog] handleConfirm, isEdit:', props.isEdit, '编辑器数量:', latestEditors.length)

  const validationResult = validatePhraseEditors(latestEditors)
  logger.info('[PhraseDialog] 验证结果:', validationResult.valid, '有效编辑器:', validationResult.validEditors.length)

  if (!validationResult.valid) {
    const errorSummary = getErrorSummary(validationResult.errors)
    logger.warn('[PhraseDialog] 验证失败, errorCount:', validationResult.errors.length)
    toast.error(errorSummary)
    return
  }

  const validEditors = validationResult.validEditors

  if (validEditors.length === 0) {
    toast.warning(t('phrase.noValidPhrase'))
    return
  }

  // 如果是新增，检查是否可以添加
  if (!props.isEdit) {
    const newCount = props.isEdit ? 0 : validEditors.length
    if (!canAddPhrase(props.phrasesCount + newCount - 1)) {
      toast.warning(t('profile.permission.phraseLimitReached'))
      return
    }
  }

  logger.info('[PhraseDialog] 发送 confirm 事件, validEditors数量:', validEditors.length)

  // 只发出 confirm 事件，由父组件负责异步处理后端调用、显示提示和关闭对话框
  if (validEditors.length === 1) {
    emit('confirm', {
      ...validEditors[0],
      id: props.isEdit ? props.initialData.id : undefined
    })
  } else {
    emit('confirm', validEditors.map((editor, index) => ({
      ...editor,
      id: props.isEdit && index === 0 ? props.initialData.id : undefined
    })))
  }
}
</script>

<style scoped>
:deep(.phrase-dialog .dialog-body) {
  padding: var(--spacing-md);
}

/* .quota-hint 基础样式见全局 components.css；此处仅保留差异覆盖 */
.quota-hint {
  margin-top: var(--spacing-md);
}
</style>
