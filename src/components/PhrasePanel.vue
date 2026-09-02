<template>
  <section class="phrase-panel">
    <div class="panel-header">
      <span class="panel-title">{{ t('phrase.listTitle') }}</span>
      <div class="panel-buttons">
        <button class="icon-btn" @click="handleAddClick" :title="t('phrase.add')" :aria-label="t('phrase.add')">➕</button>
        <button class="icon-btn" @click="handleBatchEditClick" :title="t('menu.batchEdit')" :aria-label="t('menu.batchEdit')">📋</button>
        <button class="icon-btn" @click="$emit('show-batch-category')" :title="t('batchCategory.title')" :aria-label="t('batchCategory.title')"><FolderCog :size="14" /></button>
        <button class="icon-btn" @click="handleSortClick" :title="t('menu.phraseSort')" :aria-label="t('menu.phraseSort')">
          <ArrowUpDown :size="14" />
        </button>
      </div>
    </div>
    <div class="phrase-table" role="table">
      <div class="table-header" role="row">
        <div class="table-cell col-name" role="columnheader">{{ t('phrase.name') }}</div>
        <div class="table-cell col-content" role="columnheader">{{ t('phrase.content') }}</div>
      </div>
      <div class="table-body" ref="tableBodyRef">
        <div v-if="isLoading" class="list-state">{{ t('phrase.loading') }}</div>
        <div v-else-if="loadError" class="list-state list-error">
          <span>{{ loadError }}</span>
          <Button variant="outline" size="sm" @click="$emit('retry')">{{ t('phrase.retry') }}</Button>
        </div>
        <div v-else-if="filteredPhrases.length === 0" class="list-state">
          <span>{{ searchQuery ? t('phrase.noSearchResults') : t('phrase.empty') }}</span>
          <Button v-if="searchQuery" variant="outline" size="sm" @click="$emit('clear-search')">{{ t('phrase.clearSearch') }}</Button>
          <Button v-else size="sm" @click="handleAddClick">{{ t('phrase.addFirst') }}</Button>
        </div>
        <div
          v-else
          v-for="(phrase, index) in filteredPhrases"
          :key="phrase.id"
          class="table-row-wrapper"
          role="row"
        >
          <div
            class="table-row"
            :class="{
              'is-context-menu-target': contextMenuPhraseId === phrase.id,
              'is-keyboard-focused': props.focusedPhraseIndex === index,
              'is-executing': executingPhraseIds.has(phrase.id),
              'is-success': successfulPhraseIds.has(phrase.id)
            }"
            @click="handleRowClick(phrase)"
            @contextmenu.prevent="handleRowContextmenu($event, phrase)"
          >
            <div class="table-cell col-name" role="cell">
              <span class="phrase-name-text">{{ phrase.name }}</span>
              <span v-if="isFavorite(phrase)" class="phrase-tag favorite-tag" :title="t('category.favorite')">★</span>
              <span v-if="executingPhraseIds.has(phrase.id)" class="phrase-tag executing-tag">…</span>
              <span v-else-if="successfulPhraseIds.has(phrase.id)" class="phrase-tag success-tag">✓</span>
              <span v-if="!phrase.is_basic_mode" class="phrase-tag pro-tag" :title="t('phrase.proTagTip')">PRO</span>
              <span v-if="phrase.hidden" class="phrase-tag hidden-tag">🔒</span>
              <span v-if="phrase.type !== 'text'" class="phrase-tag type-tag">[{{ phrase.type }}]</span>
            </div>
            <div class="table-cell col-content" role="cell">
              <span class="content-text">{{ phrase.hidden ? '********' : getDisplayContent(phrase.content) }}</span>
              <PhraseImagePreview
                :phrase="phrase"
                :is-tauri="isTauri"
                :get-image-url="getImageUrl"
                :get-image-paths="getImagePaths"
              />
              <TooltipProvider>
                <Tooltip>
                  <TooltipTrigger as-child>
                    <Button
                      v-if="!phrase.is_basic_mode"
                      variant="ghost"
                      size="icon"
                      class="output-all-btn"
                      :aria-label="t('phrase.outputAllWithoutAfterExecute')"
                      @click.stop="handleOutputAllContentItemsWithoutAfterExecute(phrase)"
                    >
                      <Crosshair :size="14" />
                    </Button>
                  </TooltipTrigger>
                  <TooltipContent side="top">{{ t('phrase.outputAllWithoutAfterExecute') }}</TooltipContent>
                </Tooltip>
              </TooltipProvider>
              <TooltipProvider>
                <Tooltip>
                  <TooltipTrigger as-child>
                    <Button
                      variant="ghost"
                      size="icon"
                      class="copy-btn"
                      :aria-label="t('phrase.copyDefaultContentItemOnly')"
                      @click.stop="handleCopy(phrase)"
                    >
                      <Copy :size="14" />
                    </Button>
                  </TooltipTrigger>
                  <TooltipContent side="top">{{ t('phrase.copyDefaultContentItemOnly') }}</TooltipContent>
                </Tooltip>
              </TooltipProvider>
            </div>
          </div>
        </div>
      </div>
    </div>
  </section>
</template>

<script setup>
// TODO 问题56：当前短语列表使用普通 v-for 渲染所有项目，当短语数量较多（>500）时
// 会出现明显卡顿。后续应引入虚拟滚动库（如 vue-virtual-scroller）以优化性能。
// 引入虚拟滚动时需注意：现有 row click/dblclick/contextmenu 事件、键盘聚焦逻辑、
// PhraseImagePreview 预览组件都需要适配虚拟列表的渲染机制。
import { computed, ref } from 'vue'
import { Copy, Crosshair, ArrowUpDown, FolderCog } from 'lucide-vue-next'
import { Button } from '@/components/ui/button'
import { Tooltip, TooltipContent, TooltipProvider, TooltipTrigger } from '@/components/ui/tooltip'
import { useToast } from '@/components/ui/toast'
import { summarizeError } from '@/utils/logPrivacy.js'
import { convertFileSrc } from '@tauri-apps/api/core'
import {
  getContentText,
  filterPhrasesByCategory,
  filterPhrasesBySearchQuery
} from '../utils/phraseActions.js'
import { usePermission } from '../composables/usePermission.js'
import { useI18n } from '../i18n'
import PhraseImagePreview from './PhraseImagePreview.vue'

const { t } = useI18n()
const toast = useToast()
const { canAddPhrase, canBatchAdd } = usePermission()

const isTauri = typeof window !== 'undefined' && window.__TAURI_INTERNALS__

const props = defineProps({
  phrases: {
    type: Array,
    required: true
  },
  phrasesCount: {
    type: Number,
    default: 0
  },
  selectedCategoryId: {
    type: String,
    default: ''
  },
  searchQuery: {
    type: String,
    default: ''
  },
  contextMenuPhraseId: {
    type: String,
    default: null
  },
  focusedPhraseIndex: {
    type: Number,
    default: -1
  },
  isLoading: {
    type: Boolean,
    default: false
  },
  loadError: {
    type: String,
    default: ''
  },
  executingPhraseIds: {
    type: Object,
    default: () => new Set()
  },
  successfulPhraseIds: {
    type: Object,
    default: () => new Set()
  }
})

const emit = defineEmits([
  'show-add',
  'show-batch-edit',
  'show-batch-category',
  'show-phrase-sort',
  'retry',
  'clear-search',
  'output',
  'edit',
  'delete',
  'context-menu',
  'copy-phrase',
  'output-all',
  'output-all-content-items-with-after-execute',
  'output-all-content-items-without-after-execute'
])

const tableBodyRef = ref(null)

const filteredPhrases = computed(() => {
  // 问题9：在分类过滤后增加搜索过滤，使搜索框输入能够过滤列表
  // 问题53/54：复用 utils 中的过滤函数，避免重复逻辑
  let result = filterPhrasesByCategory(props.phrases || [], props.selectedCategoryId)
  result = filterPhrasesBySearchQuery(result, props.searchQuery)
  return result
})

const handleRowClick = (row) => {
  if (props.executingPhraseIds.has(row.id)) return
  emit('output-all-content-items-with-after-execute', row)
}

const handleRowContextmenu = (e, row) => {
  emit('context-menu', e, row)
}

const handleCopy = (phrase) => {
  emit('copy-phrase', phrase)
}

const isFavorite = phrase => (phrase.category_ids || []).includes('favorite') || phrase.category_id === 'favorite'

const handleOutputAllContentItemsWithoutAfterExecute = (phrase) => {
  emit('output-all-content-items-without-after-execute', phrase)
}

const handleAddClick = () => {
  if (!canAddPhrase(props.phrasesCount)) {
    toast.warning(t('profile.permission.phraseLimitWarning'))
    return
  }
  emit('show-add')
}

const handleBatchEditClick = () => {
  if (!canBatchAdd()) {
    toast.warning(t('profile.permission.phraseLimitWarning'))
    return
  }
  emit('show-batch-edit')
}

const handleSortClick = () => {
  emit('show-phrase-sort')
}

const getContentArray = (content) => {
  return Array.isArray(content) ? content : [content]
}

const getDisplayContent = (content) => {
  const contentArray = getContentArray(content)
  const firstContent = contentArray[0] || ''
  const firstText = getContentText(firstContent)
  const displayText = firstText.length > 30 ? firstText.substring(0, 30) + '...' : firstText
  if (contentArray.length > 1) {
    return `${displayText} (+${contentArray.length - 1})`
  }
  return displayText
}

const getImageUrl = (path) => {
  if (!path) return null
  if (isTauri) {
    try {
      return convertFileSrc(path)
    } catch (error) {
      console.error('Failed to convert file path:', summarizeError(error))
      return null
    }
  }
  return path
}

const getImagePaths = (content) => {
  const contentArray = getContentArray(content)
  const paths = []
  for (const item of contentArray) {
    const text = getContentText(item)
    if (text) {
      const items = text.split(';').filter(p => p.trim())
      paths.push(...items)
    }
  }
  return paths
}
</script>

<style scoped>
.list-state {
  display: flex;
  flex-direction: column;
  gap: var(--spacing-sm);
  min-height: 180px;
  align-items: center;
  justify-content: center;
  padding: var(--spacing-lg);
  color: var(--text-muted);
  text-align: center;
}

.list-error { color: var(--error-color); }
.table-row.is-executing { opacity: 0.65; cursor: progress; pointer-events: none; }
.executing-tag { animation: pulse 1s ease-in-out infinite; }

.phrase-panel {
  flex: 1;
  display: flex;
  flex-direction: column;
  border-top-right-radius: var(--border-radius);
  border-bottom-right-radius: var(--border-radius);
  overflow: hidden;
  box-shadow: var(--shadow-sm);
  z-index: var(--z-panel);
}

/* .panel-header / .panel-title / .panel-buttons / .icon-btn 已抽取到全局 components.css */
/* 仅保留本组件特有的 padding 覆盖 */
.panel-header {
  padding: 0 var(--spacing-sm-m);
}

.phrase-table {
  flex: 1;
  display: flex;
  flex-direction: column;
  overflow: hidden;
}

.table-header {
  display: flex;
  height: var(--panel-header-height);
  flex-shrink: 0;
  font-size: var(--font-size-sm);
  font-weight: var(--font-weight-semibold);
}

.table-cell {
  display: flex;
  align-items: center;
  padding: var(--spacing-xs-m) var(--spacing-sm);
}

.col-name {
  width: 170px;
  flex-shrink: 0;
  overflow: hidden;
  display: flex;
}

.col-content {
  flex: 1;
  min-width: 0;
  overflow: hidden;
}

.table-body {
  flex: 1;
  min-height: 0;
  overflow-y: auto;
  overscroll-behavior: contain;
}

.table-row-wrapper {
  width: 100%;
}

.table-row {
  display: flex;
  height: var(--panel-header-height);
  cursor: pointer;
  font-size: var(--font-size-sm);
  transition: background-color var(--transition-normal), color var(--transition-normal);
  border-radius: var(--border-radius-small);
  margin: var(--spacing-2xs) var(--spacing-xs);
  position: relative;
  overflow: hidden;
}

.table-row:hover {
  background-color: var(--hover-color);
  box-shadow: var(--shadow-sm);
  transform: translateY(-1px);
}

.table-row.is-context-menu-target {
  background-color: var(--hover-color);
  box-shadow: var(--shadow-sm);
}

.table-row.is-keyboard-focused {
  background-color: var(--accent-color);
  color: var(--button-bg);
  box-shadow: var(--ring-shadow-strong);
}

.phrase-name-text {
  margin-right: var(--spacing-xs);
  overflow: hidden;
  text-overflow: ellipsis;
  white-space: nowrap;
  flex: 1;
  min-width: 0;
}

.phrase-tag {
  font-size: var(--font-size-2xs);
  padding: 1px var(--spacing-xs);
  border-radius: var(--border-radius-small);
  margin-left: var(--spacing-xs);
  flex-shrink: 0;
}

.favorite-tag {
  color: #f59e0b;
  background: color-mix(in srgb, #f59e0b 16%, transparent);
}

.hidden-tag {
  background-color: var(--button-bg);
}

.type-tag {
  background-color: var(--button-bg);
}

/* 专业版短语标记：主色徽章，与普通（基础版）短语区分 */
.pro-tag {
  background-color: var(--accent-color-light);
  color: var(--accent-color);
  font-size: var(--font-size-2xs);
  font-weight: var(--font-weight-semibold);
  letter-spacing: 0.5px;
}

.content-text {
  flex: 1;
  overflow: hidden;
  text-overflow: ellipsis;
  white-space: nowrap;
}

.output-all-btn,
.copy-btn,
.preview-btn {
  opacity: 0;
  transition: opacity var(--transition-fast), background-color var(--transition-fast);
  margin-left: var(--spacing-xs);
  flex-shrink: 0;
  width: 24px;
  height: 24px;
  padding: 0;
}

.output-all-btn:hover,
.copy-btn:hover,
.preview-btn:hover {
  transform: translateY(-1px);
  box-shadow: var(--shadow-sm);
}

.output-all-btn:active,
.copy-btn:active,
.preview-btn:active {
  transform: translateY(0);
  box-shadow: none;
}

.table-row:hover .output-all-btn,
.table-row:hover .copy-btn,
.table-row:hover .preview-btn {
  opacity: 1;
}

/* 键盘焦点时也显示操作按钮（无障碍：键盘用户需要看到按钮才能操作） */
.output-all-btn:focus-visible,
.copy-btn:focus-visible,
.preview-btn:focus-visible {
  opacity: 1;
}
</style>
