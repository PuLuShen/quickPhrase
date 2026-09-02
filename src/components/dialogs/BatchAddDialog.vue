<template>
  <FullscreenDialog
    :model-value="modelValue"
    :title="t('batchAdd.title')"
    custom-class="batch-add-dialog"
    :header-title="t('batchAdd.headerTitle')"
    :header-subtitle="t('batchAdd.headerSubtitle')"
    :show-add-button="false"
    :footer-hint="t('batchAdd.footerHint', { count: phraseEditors.length })"
    :show-cancel-button="false"
    :confirm-text="t('batchAdd.confirmText')"
    :confirm-icon="Check"
    body-class="batch-add-body"
    :show-expanded-panel="showDynamicPanel"
    @update:model-value="handleClose"
    @confirm="handleConfirm"
  >
    <!-- 页头操作按钮 -->
    <template #headerActions>
      <Button @click="toggleDynamicPanel">
        <Plus class="h-4 w-4" />
        {{ t('phrase.insertDynamicPhrase') }}
      </Button>
    </template>

    <!-- 主内容区域 -->
    <div class="tips-section">
      <div class="tip-item">
        <Info class="tip-icon h-4 w-4" />
        <span>{{ t('batchAdd.tip1') }}</span>
      </div>
      <div class="tip-item">
        <Bookmark class="tip-icon h-4 w-4" />
        <span>{{ t('batchAdd.tip2') }}</span>
      </div>
    </div>

    <div v-if="showQuotaHint" class="quota-hint">
      <Info class="h-4 w-4" />
      <span>{{ t('profile.permission.remaining') }}: {{ remainingQuota }}</span>
    </div>

    <div class="phrase-editor-list">
      <transition-group name="list">
        <div
          v-for="(item, index) in phraseEditors"
          :key="item._localId"
          class="phrase-editor-item"
        >
          <PhraseEditorCard
            :ref="el => setPhraseEditorRef(index, el)"
            :initial-data="item"
            :categories="categories"
            :show-delete="phraseEditors.length > 1"
            :card-index="index"
            @update="handlePhraseUpdate(index, $event)"
            @delete="removePhraseEditor(index)"
            @focus="handleCardFocus"
          />
        </div>
      </transition-group>

      <!-- 追加短语按钮 -->
      <div class="add-phrase-btn-wrapper">
        <Button size="lg" class="add-phrase-btn" @click="addPhraseEditor">
          <Plus class="h-4 w-4" />
          {{ t('batchAdd.addPhrase') }}
        </Button>
      </div>
    </div>

    <!-- 扩展面板：动态短语 -->
    <template #expandedPanel>
      <DynamicVariablePanel @select="handleDynamicVariableSelect" />
    </template>
  </FullscreenDialog>
</template>

<script setup>
import { ref, computed } from 'vue'
import { invoke } from '@tauri-apps/api/core'
import { useToast } from '@/components/ui/toast'
import { Check, Info, Bookmark, Plus } from 'lucide-vue-next'
import { Button } from '@/components/ui/button'
import FullscreenDialog from '../common/FullscreenDialog.vue'
import PhraseEditorCard from '../PhraseEditorCard.vue'
import DynamicVariablePanel from '../DynamicVariablePanel.vue'
import { createEmptyPhraseData } from '../../utils/phraseDataConverter'
import { handleInvokeError } from '../../utils/errorHandler.js'
import { getContentText } from '../../utils/phraseActions.js'
import { useWindowResize } from '../../composables/useWindowResize.js'
import { useI18n } from '../../i18n'
import { usePermission } from '../../composables/usePermission.js'
import { isTauri } from '../../utils/env.js'

const { t } = useI18n()
const toast = useToast()
const { canAddPhrase, getPhraseLimit, hasPhraseLimit } = usePermission()
const { expandWindow, restoreWindow } = useWindowResize()

// 生成稳定的本地唯一 ID，用于 v-for :key，避免删除中间项时组件状态错位
let localIdCounter = 0
const createPhraseEditor = (categoryId) => {
  const data = createEmptyPhraseData(categoryId)
  data._localId = `ba-${++localIdCounter}`
  return data
}

const props = defineProps({
  modelValue: {
    type: Boolean,
    default: false
  },
  selectedCategoryId: {
    type: String,
    default: ''
  },
  categories: {
    type: Array,
    default: () => []
  },
  phrasesCount: {
    type: Number,
    default: 0
  }
})

const emit = defineEmits(['update:modelValue', 'phrase-added'])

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

const phraseEditors = ref([createPhraseEditor(props.selectedCategoryId)])

// 计算剩余配额
const remainingQuota = computed(() => {
  if (!hasPhraseLimit.value) return null
  const limit = getPhraseLimit()
  return limit - props.phrasesCount
})

// 是否显示配额提示
const showQuotaHint = computed(() => {
  return hasPhraseLimit.value && remainingQuota.value !== null
})

// 动态短语面板相关
const showDynamicPanel = ref(false)
const phraseEditorRefs = ref({})
const focusedCardIndex = ref(-1)

// 设置 PhraseEditorCard 的 ref
const setPhraseEditorRef = (index, el) => {
  if (el) {
    phraseEditorRefs.value[index] = el
  }
}

// 处理卡片聚焦事件
const handleCardFocus = (cardIndex) => {
  focusedCardIndex.value = cardIndex
}

// 切换动态短语面板
const toggleDynamicPanel = async () => {
  showDynamicPanel.value = !showDynamicPanel.value
  if (showDynamicPanel.value) {
    await expandWindow(2)
  } else {
    await restoreWindow()
  }
}

// 处理动态变量选择
const handleDynamicVariableSelect = (variable) => {
  if (focusedCardIndex.value >= 0 && phraseEditorRefs.value[focusedCardIndex.value]) {
    const success = phraseEditorRefs.value[focusedCardIndex.value].insertDynamicVariable(variable)
    if (!success) {
      toast.warning(t('phrase.selectTargetFirst'))
    }
  } else {
    toast.warning(t('phrase.selectTargetFirst'))
  }
}

const handleClose = () => {
  // 关闭动态面板并恢复窗口大小
  if (showDynamicPanel.value) {
    showDynamicPanel.value = false
    restoreWindow()
  }
  phraseEditors.value = [createPhraseEditor(props.selectedCategoryId)]
  phraseEditorRefs.value = {}
  emit('update:modelValue', false)
}

const addPhraseEditor = () => {
  phraseEditors.value.push(createPhraseEditor(props.selectedCategoryId))
}

const removePhraseEditor = (index) => {
  if (phraseEditors.value.length > 1) {
    phraseEditors.value.splice(index, 1)
  }
}

const handlePhraseUpdate = (index, data) => {
  phraseEditors.value[index] = data
}

const handleConfirm = async () => {
  const validPhrases = phraseEditors.value.filter(p => {
    const hasName = p.name.trim()
    const hasContent = Array.isArray(p.content)
      ? p.content.some(item => getContentText(item) && getContentText(item).trim())
      : getContentText(p.content) && getContentText(p.content).trim()
    return hasName && (hasContent || p.type !== 'text')
  })

  if (validPhrases.length === 0) {
    toast.warning(t('batchAdd.noValidPhrase'))
    return
  }

  // 检查是否会超过短语上限
  if (hasPhraseLimit.value) {
    const limit = getPhraseLimit()
    const availableSlots = limit - props.phrasesCount
    if (availableSlots <= 0) {
      toast.warning(t('profile.permission.phraseLimitReached'))
      return
    }
    if (validPhrases.length > availableSlots) {
      toast.warning(t('profile.permission.batchAddLimitWarning', { count: availableSlots }))
      // 限制添加数量
      validPhrases.splice(availableSlots)
    }
  }

  let successCount = 0
  let failCount = 0

  for (const phrase of validPhrases) {
    const contentArray = convertToBackendFormat(phrase.content)

    if (isTauri) {
      try {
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
          successCount++
        } else {
          failCount++
        }
      } catch (error) {
        handleInvokeError(error, '添加短语', { showMessage: false })
        failCount++
      }
    }
  }

  if (successCount > 0) {
    const failedSuffix = failCount > 0 ? t('batchAdd.addFailedSuffix', { count: failCount }) : ''
    toast.success(t('phraseStatus.addedCount', { success: successCount, failed: failedSuffix }))
    handleClose()
  } else {
    toast.error(t('batchAdd.addFailed'))
  }
}
</script>

<style scoped>
:deep(.batch-add-body) {
  padding: var(--spacing-xl);
}

.tips-section {
  display: flex;
  flex-wrap: wrap;
  gap: var(--spacing-lg);
  margin-bottom: var(--spacing-xl);
  padding: var(--spacing-lg) var(--spacing-lg-m);
  background: var(--list-bg);
  border-radius: var(--border-radius-large);
  border: 1px solid var(--border-color);
}

.tip-item {
  display: flex;
  align-items: center;
  gap: var(--spacing-sm);
  font-size: var(--font-size-md);
  color: var(--text-muted);
}

.tip-icon {
  color: var(--accent-color);
}

.phrase-editor-list {
  width: 100%;
  margin: 0 auto;
  display: flex;
  flex-direction: column;
  gap: var(--spacing-lg-m);
}

.phrase-editor-item {
  position: relative;
}

.list-enter-active,
.list-leave-active {
  transition: opacity var(--transition-slow), transform var(--transition-slow);
}

.list-enter-from,
.list-leave-to {
  opacity: 0;
  transform: translateX(-30px);
}

/* 追加短语按钮 */
.add-phrase-btn-wrapper {
  display: flex;
  justify-content: center;
  padding: var(--spacing-sm) 0;
}

.add-phrase-btn {
  width: 100%;
  max-width: 400px;
  border-radius: var(--border-radius-large);
  border: 2px dashed var(--border-color);
  background: transparent;
  color: var(--accent-color);
  transition: border-color var(--transition-slow), background-color var(--transition-slow);
}

.add-phrase-btn:hover {
  border-color: var(--accent-color);
  background: var(--active-overlay-color);
}

/* .quota-hint 基础样式见全局 components.css；此处仅保留差异覆盖 */
.quota-hint {
  margin-bottom: var(--spacing-lg);
}
</style>
