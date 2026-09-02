<template>
  <div class="phrase-editor-list">
    <draggable
      v-model="localEditors"
      :animation="200"
      ghost-class="ghost-card"
      :handle="sortable ? '.card-drag-handle' : ''"
      :force-fallback="true"
      :disabled="!sortable"
      group="phrase-cards"
      item-key="id"
      @change="handleDragChange"
    >
      <template #item="{ element, index }">
        <div 
          class="phrase-card-wrapper"
          @mouseenter="hoveredCardIndex = index"
          @mouseleave="hoveredCardIndex = -1"
        >
          <div
            class="card-drag-handle"
            v-show="sortable && localEditors.length > 1 && hoveredCardIndex === index"
            :title="t('phrase.dragSort')"
            :aria-label="t('phrase.dragSort')"
          >
            <GripVertical :size="16" />
          </div>
          <PhraseEditorCard
            :key="element.id || element._localId || `new-card-${index}`"
            :ref="el => setCardRef(index, el)"
            :initial-data="element"
            :categories="categories"
            :phrases="phrases"
            :show-delete="localEditors.length > 1"
            :default-collapsed="defaultCollapsed"
            :card-index="index"
            @update="handlePhraseUpdate(index, $event)"
            @delete="handlePhraseDelete(index)"
            @focus="handleCardFocus"
          />
        </div>
      </template>
    </draggable>
    <div v-if="showAddButton" class="add-phrase-btn" @click="handleAddPhrase">
      <Plus :size="16" />
      <span>{{ t('phrase.addPhrase') }}</span>
    </div>
  </div>
</template>

<script setup>
import { ref, computed } from 'vue'
import { GripVertical, Plus } from 'lucide-vue-next'
import draggable from 'vuedraggable'
import PhraseEditorCard from './PhraseEditorCard.vue'
import { useI18n } from '../i18n'

const { t } = useI18n()

const props = defineProps({
  editors: {
    type: Array,
    default: () => []
  },
  categories: {
    type: Array,
    default: () => []
  },
  phrases: {
    type: Array,
    default: () => []
  },
  defaultCollapsed: {
    type: Boolean,
    default: false
  },
  showAddButton: {
    type: Boolean,
    default: true
  },
  // 是否允许拖拽排序（批量编辑中已摘除排序功能，由独立的排序页面负责）
  sortable: {
    type: Boolean,
    default: true
  }
})

const emit = defineEmits(['update:editors', 'update', 'delete', 'add'])

const hoveredCardIndex = ref(-1)
const cardRefs = ref({})
const focusedCardIndex = ref(-1)

const localEditors = computed({
  get: () => props.editors,
  set: (value) => emit('update:editors', value)
})

const setCardRef = (index, el) => {
  if (el) {
    cardRefs.value[index] = el
  }
}

const handleDragChange = () => {
  emit('update:editors', localEditors.value)
}

// 问题57：浅比较关键字段，避免 JSON.stringify 的性能开销和误判
// 仅当关键字段变化时才 emit，由 Vue 响应式系统处理后续去重
const shallowArraysEqual = (a, b) => {
  if (!Array.isArray(a) || !Array.isArray(b)) return a === b
  if (a.length !== b.length) return false
  for (let i = 0; i < a.length; i++) {
    if (a[i] !== b[i]) return false
  }
  return true
}

const contentArraysEqual = (a, b) => {
  if (!Array.isArray(a) || !Array.isArray(b)) return a === b
  if (a.length !== b.length) return false
  for (let i = 0; i < a.length; i++) {
    const ai = a[i] || {}
    const bi = b[i] || {}
    if (ai.text !== bi.text ||
        ai.afterExecutePhraseId !== bi.afterExecutePhraseId ||
        ai.afterExecuteDelay !== bi.afterExecuteDelay) {
      return false
    }
  }
  return true
}

const handlePhraseUpdate = (index, data) => {
  const currentData = localEditors.value[index]
  if (!currentData) {
    return
  }
  const hasChanged =
    currentData.id !== data.id ||
    currentData.name !== data.name ||
    currentData.type !== data.type ||
    currentData.hidden !== data.hidden ||
    currentData.shortcut !== data.shortcut ||
    currentData.isBasicMode !== data.isBasicMode ||
    currentData.defaultOutputIndex !== data.defaultOutputIndex ||
    !contentArraysEqual(currentData.content, data.content) ||
    !shallowArraysEqual(currentData.categoryIds, data.categoryIds)
  if (!hasChanged) {
    return
  }
  const newEditors = localEditors.value.map((item, i) =>
    i === index ? data : item
  )
  emit('update:editors', newEditors)
  emit('update', index, data)
}

const handlePhraseDelete = (index) => {
  emit('delete', index)
}

const handleAddPhrase = () => {
  emit('add')
}

const handleCardFocus = (cardIndex) => {
  focusedCardIndex.value = cardIndex
}

const insertDynamicVariable = (variable) => {
  if (focusedCardIndex.value >= 0 && cardRefs.value[focusedCardIndex.value]) {
    const success = cardRefs.value[focusedCardIndex.value].insertDynamicVariable(variable)
    return success
  }
  return false
}

// 从所有卡片组件直接读取最新数据，避免响应式传播延迟
const getEditorsData = () => {
  const editors = []
  const indices = Object.keys(cardRefs.value).sort((a, b) => Number(a) - Number(b))
  for (const index of indices) {
    const card = cardRefs.value[index]
    if (card && card.getData) {
      editors.push(card.getData())
    }
  }
  // 如果通过 cardRefs 获取失败（如 ref 未正确设置），返回空数组，由调用方决定是否回退
  return editors
}

defineExpose({
  insertDynamicVariable,
  cardRefs,
  getEditorsData
})
</script>

<style scoped>
.phrase-editor-list {
  width: 100%;
  margin: var(--spacing-sm) auto;
  display: flex;
  flex-direction: column;
  gap: var(--spacing-xs);
  padding: 0 0 0 var(--spacing-sm);
  min-height: 0;
  overscroll-behavior: contain;
}

.phrase-card-wrapper {
  display: flex;
  position: relative;
  width: 100%;
}

.card-drag-handle {
  position: absolute;
  left: calc(-1 * var(--spacing-sm-m));
  top: calc(-1 * var(--spacing-sm-m));
  width: 28px;
  height: 28px;
  display: flex;
  align-items: center;
  justify-content: center;
  cursor: grab;
  color: var(--text-secondary);
  background: var(--list-bg);
  border: 1px solid var(--border-color);
  border-radius: var(--border-radius-medium);
  z-index: var(--z-bar);
  transition: color var(--transition-normal), border-color var(--transition-normal), background-color var(--transition-normal);
  box-shadow: var(--shadow-md);
}

.card-drag-handle:hover {
  color: var(--accent-color);
  border-color: var(--accent-color);
  background: var(--accent-color-light);
}

.card-drag-handle:active {
  cursor: grabbing;
}

.ghost-card {
  opacity: 0.5;
  background: var(--accent-color-light);
  border-radius: var(--border-radius-large);
}

.add-phrase-btn {
  display: flex;
  align-items: center;
  justify-content: center;
  gap: var(--spacing-sm);
  padding: var(--spacing-md) var(--spacing-lg);
  margin: var(--spacing-xs) 0 0 0;
  border: 2px dashed var(--border-color);
  border-radius: var(--border-radius-large);
  background: transparent;
  color: var(--text-secondary);
  cursor: pointer;
  transition: border-color var(--transition-normal), color var(--transition-normal), background-color var(--transition-normal);
  font-size: var(--font-size-base);
}

.add-phrase-btn:hover {
  border-color: var(--accent-color);
  color: var(--accent-color);
  background: var(--accent-color-light);
}
</style>
