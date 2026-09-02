<template>
  <FullscreenDialog
    :model-value="modelValue"
    :title="t('phraseSort.title')"
    custom-class="phrase-sort-dialog"
    :header-title="t('phraseSort.title')"
    :header-subtitle="t('phraseSort.subtitle')"
    :show-add-button="false"
    :show-cancel-button="false"
    :footer-hint="t('phraseSort.phraseCount', { count: displayList.length })"
    :confirm-text="t('phraseSort.save')"
    :confirm-icon="Check"
    @update:model-value="handleClose"
    @confirm="handleSave"
  >
    <div v-if="displayList.length === 0" class="sort-empty">
      <Empty :description="t('phraseSort.empty')" />
    </div>

    <div v-else class="sort-list">
      <div v-for="(phrase, index) in displayList" :key="phrase.id" class="sort-row">
        <span class="sort-index">{{ index + 1 }}</span>
        <div class="sort-info">
          <span class="sort-name text-truncate">{{ phrase.name || t('phrase.unnamed') }}</span>
          <span v-if="phrase.type !== 'text'" class="sort-type">[{{ phrase.type }}]</span>
        </div>
        <div class="sort-actions">
          <Button
            variant="outline"
            size="sm"
            :disabled="index === 0"
            @click="move(index, -1)"
          >
            <ChevronUp :size="14" />
            <span class="sort-btn-text">{{ t('phraseSort.moveUp') }}</span>
          </Button>
          <Button
            variant="outline"
            size="sm"
            :disabled="index === displayList.length - 1"
            @click="move(index, 1)"
          >
            <ChevronDown :size="14" />
            <span class="sort-btn-text">{{ t('phraseSort.moveDown') }}</span>
          </Button>
        </div>
      </div>
    </div>

    <div class="sort-hint">{{ t('phraseSort.hint') }}</div>
  </FullscreenDialog>
</template>

<script setup>
import { ref, watch } from 'vue'
import { invoke } from '@tauri-apps/api/core'
import { Check, ChevronUp, ChevronDown } from 'lucide-vue-next'
import { Button } from '@/components/ui/button'
import { Empty } from '@/components/ui/empty'
import FullscreenDialog from '../common/FullscreenDialog.vue'
import { filterPhrasesByCategory } from '../../utils/phraseActions.js'
import { useToast } from '@/components/ui/toast'
import { handleInvokeError } from '../../utils/errorHandler.js'
import { useI18n } from '../../i18n'
import { isTauri } from '../../utils/env.js'

const { t } = useI18n()
const toast = useToast()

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
  }
})

const emit = defineEmits(['update:modelValue', 'saved'])

// 全局顺序副本（保存时按此提交 reorder_phrases）
const localPhrases = ref([])
// 当前分类的显示顺序（上移/下移操作的对象）
const displayList = ref([])

const load = () => {
  // 浅拷贝数组即可：仅调整顺序，不修改短语对象本身
  localPhrases.value = [...props.phrases]
  displayList.value = filterPhrasesByCategory(localPhrases.value, props.selectedCategoryId).map(p => p)
}

watch(() => props.modelValue, (newVal) => {
  if (newVal) {
    load()
  }
})

const move = (index, dir) => {
  const target = index + dir
  if (target < 0 || target >= displayList.value.length) return
  const arr = [...displayList.value]
  const [item] = arr.splice(index, 1)
  arr.splice(target, 0, item)
  displayList.value = arr
}

const handleClose = () => {
  emit('update:modelValue', false)
}

const handleSave = async () => {
  // 将当前分类的新顺序写回全局列表：其它分类的短语保持原位置与相对顺序
  const categoryIds = new Set(displayList.value.map(p => p.id))
  let idx = 0
  const reordered = localPhrases.value.map(p =>
    categoryIds.has(p.id) ? displayList.value[idx++] : p
  )

  if (isTauri) {
    try {
      const success = await invoke('reorder_phrases', {
        phraseIds: reordered.map(p => p.id)
      })
      if (success) {
        emit('saved', reordered)
        toast.success(t('phraseSort.saved'))
        handleClose()
      } else {
        toast.error(t('phraseSort.saveFailed'))
      }
    } catch (error) {
      handleInvokeError(error, t('phraseSort.save'))
    }
  } else {
    emit('saved', reordered)
    toast.success(t('phraseSort.saved'))
    handleClose()
  }
}
</script>

<style scoped>
.sort-empty {
  display: flex;
  align-items: center;
  justify-content: center;
  min-height: 300px;
}

.sort-list {
  display: flex;
  flex-direction: column;
  gap: var(--spacing-xs);
  max-width: 720px;
  margin: 0 auto;
  width: 100%;
}

.sort-row {
  display: flex;
  align-items: center;
  gap: var(--spacing-md);
  padding: var(--spacing-sm) var(--spacing-md);
  background: var(--list-bg);
  border: 1px solid var(--border-color);
  border-radius: var(--border-radius);
  transition: background-color var(--transition-fast), border-color var(--transition-fast);
}

.sort-row:hover {
  background: var(--hover-color);
  border-color: var(--accent-color);
}

.sort-index {
  flex-shrink: 0;
  width: 28px;
  height: 28px;
  display: flex;
  align-items: center;
  justify-content: center;
  font-size: var(--font-size-sm);
  font-weight: var(--font-weight-semibold);
  color: var(--text-secondary);
  background: var(--button-bg);
  border-radius: var(--border-radius-small);
}

.sort-info {
  display: flex;
  align-items: center;
  gap: var(--spacing-sm);
  flex: 1;
  min-width: 0;
}

.sort-name {
  font-size: var(--font-size-base);
  color: var(--fg-color);
}

.sort-type {
  font-size: var(--font-size-2xs);
  color: var(--text-muted);
  flex-shrink: 0;
}

.sort-actions {
  display: flex;
  gap: var(--spacing-xs-m);
  flex-shrink: 0;
}

.sort-btn-text {
  font-size: var(--font-size-sm);
}

.sort-hint {
  margin-top: var(--spacing-md);
  text-align: center;
  font-size: var(--font-size-sm);
  color: var(--text-muted);
}
</style>
