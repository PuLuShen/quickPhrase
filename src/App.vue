<template>
  <div class="app" :class="`theme-${currentTheme}`">
    <ToastProvider ref="toastProviderRef" />
    <div class="border-frame">
      <TitleBar
      :settings="settings"
      :is-reloading="isLoading"
      @reload-data="handleReloadData"
      @show-scratchpad="showScratchpad = true"
      @show-password-generator="showPasswordGeneratorDialog = true"
      @show-json-format="showJsonFormatDialog = true"
      @show-xml-format="showXmlFormatDialog = true"
      @show-translate="showTranslateDialog = true"
      @show-text-compare="showTextCompareDialog = true"
      @show-settings="showSettingsDialog = true"
      @show-about="showAboutDialog = true"
      @show-import-export="showImportExportDialog = true"
      @toggle-pin="togglePin"
      @close="hideWindowWithCleanup()"
    />

      <DailyQuoteBar
        :text="currentDailyQuote"
        :refresh-label="t('settings.refreshDailyQuote')"
        @refresh="refreshDailyQuote"
      />

      <main class="content-area">
        <div class="phrase-list-container">
        <div class="search-bar" v-show="showSearch">
          <input
            ref="searchInputRef"
            v-model="searchQuery"
            class="search-input"
            :placeholder="t('app.searchPlaceholder')"
            @keydown.esc="showSearch = false"
          />
          <span class="search-hint">{{ t('app.searchEscHint') }}</span>
        </div>
        <div class="splitter">
          <div class="left-panel" :style="{ width: isCategoryCollapsed ? '36px' : leftPanelWidth + 'px' }">
            <CategoryPanel
              :categories="categories"
              :categories-count="categories.length"
              :selected-category-id="selectedCategoryId"
              :collapsed="isCategoryCollapsed"
              :context-menu-category-id="contextMenuCategory?.id || null"
              :default-category-id="defaultCategoryId"
              @show-add="openCategoryDialog('add')"
              @select="selectCategory"
              @context-menu="(e, category) => showCategoryContextMenuHandler(e, category, setContextMenuCategory)"
              @toggle-collapse="handleCategoryCollapse"
            />
          </div>
          <div
            v-show="!isCategoryCollapsed"
            class="splitter-handle"
            @mousedown="startDrag"
          ></div>
          <div class="right-panel">
            <PhrasePanel
              :phrases="phrases"
              :phrases-count="phrases.length"
              :selected-category-id="selectedCategoryId"
              :search-query="searchQuery"
              :context-menu-phrase-id="contextMenuPhrase?.id || null"
              :focused-phrase-index="focusedPhraseIndex"
              :is-loading="isLoading"
              :load-error="loadError"
              :executing-phrase-ids="executingPhraseIds"
              :successful-phrase-ids="successfulPhraseIds"
              @show-add="openPhraseDialog('add')"
              @retry="loadData"
              @clear-search="searchQuery = ''"
              @show-batch-edit="showBatchEditDialog = true"
              @show-batch-category="showBatchCategoryDialog = true"
              @show-phrase-sort="showPhraseSortDialog = true"
              @output="outputPhrase"
              @edit="(phrase) => openPhraseDialog('edit', phrase)"
              @delete="deletePhrase"
              @context-menu="(e, phrase) => showPhraseContextMenuHandler(e, phrase, setContextMenuPhrase)"
              @copy-phrase="handleCopyPhrase"
              @output-all="handleOutputAll"
              @output-all-content-items-with-after-execute="outputAllContentItemsWithAfterExecute"
              @output-all-content-items-without-after-execute="outputAllContentItemsWithoutAfterExecute"
            />
          </div>
        </div>
        </div>
      </main>

      <StatusBar
        :current-category-name="currentCategoryName"
        :phrases-count="filteredPhrases.length"
      />
    </div>

    <ContextMenu
      :visible="showPhraseContextMenu"
      :position="contextMenuPosition"
      :phrase="contextMenuPhrase"
      :is-category="false"
      @close="() => hideAllContextMenus(null, setContextMenuPhrase, setContextMenuCategory)"
      @output="(phrase) => { outputPhrase(phrase); hideAllContextMenus(null, setContextMenuPhrase, setContextMenuCategory); }"
      @copy="(phrase) => { handleCopyPhrase(phrase); hideAllContextMenus(null, setContextMenuPhrase, setContextMenuCategory); }"
      @edit="handlePhraseContextMenuEdit"
      @delete="() => { deletePhrase(contextMenuPhrase.id); hideAllContextMenus(null, setContextMenuPhrase, setContextMenuCategory); }"
      @toggle-hidden="() => { togglePhraseHidden(contextMenuPhrase.id); hideAllContextMenus(null, setContextMenuPhrase, setContextMenuCategory); }"
      @toggle-favorite="handleToggleFavorite"
      @preview-image="handlePreviewImage"
      @open-file="handleOpenFileInApp"
    />

    <ContextMenu
      :visible="showCategoryContextMenu"
      :position="contextMenuPosition"
      :category="contextMenuCategory"
      :is-category="true"
      :default-category-id="defaultCategoryId"
      @close="() => hideAllContextMenus(null, setContextMenuPhrase, setContextMenuCategory)"
      @edit="handleCategoryEdit"
      @delete="handleCategoryDelete"
      @set-default-category="handleSetDefaultCategory"
    />

    <SettingsDialog
      v-model="showSettingsDialog"
      :initial-settings="settings"
      @save-settings="handleSettingsChange"
      @restore-backup="handleRestoreBackup"
    />

    <AboutDialog
      v-model="showAboutDialog"
    />

    <PasswordGeneratorDialog
      v-model="showPasswordGeneratorDialog"
      :selected-category-id="selectedCategoryId"
      @add-phrase="(phrase) => handlePasswordGeneratorAddPhrase(phrase, phrases)"
    />

    <CategoryDialog
      v-model="showCategoryDialog"
      :is-edit="categoryDialogMode === 'edit'"
      :initial-name="editingCategoryName"
      :categories-count="categories.length"
      @confirm="(name) => handleCategoryConfirm(name, categoryDialogMode, editingCategory)"
    />

    <PhraseDialog
      v-model="showPhraseDialog"
      :is-edit="phraseDialogMode === 'edit'"
      :categories="categories"
      :initialData="editingPhraseData"
      :phrases="phrases"
      :phrases-count="phrases.length"
      :default-category-id="effectiveDefaultCategoryId"
      @confirm="handlePhraseDialogConfirm"
    />

    <InputDialog
      v-model="showInputDialog"
      :prompt="inputDialogPrompt"
      :default-value="inputDialogDefault"
      @confirm="handleInputConfirm"
      @cancel="handleInputCancel"
    />

    <BatchAddDialog
      v-model="showBatchAddDialog"
      :selected-category-id="selectedCategoryId"
      :categories="categories"
      :phrases-count="phrases.length"
      @phrase-added="handleBatchEditAdded"
    />

    <BatchEditDialog
      v-model="showBatchEditDialog"
      :phrases="phrases"
      :selected-category-id="selectedCategoryId"
      :categories="categories"
      @phrase-updated="handleBatchEditUpdated"
      @phrase-added="handleBatchEditAdded"
    />

    <BatchCategoryDialog
      v-model="showBatchCategoryDialog"
      :phrases="phrases"
      :categories="categories"
      @applied="handleBatchCategoryApplied"
    />

    <PhraseSortDialog
      v-model="showPhraseSortDialog"
      :phrases="phrases"
      :selected-category-id="selectedCategoryId"
      @saved="handlePhraseSortSaved"
    />

    <TranslateDialog
      v-model="showTranslateDialog"
    />

    <ScratchpadView v-model="showScratchpad" />

    <JsonFormatDialog
      v-model="showJsonFormatDialog"
    />

    <XmlFormatDialog
      v-model="showXmlFormatDialog"
    />

    <TextCompareDialog v-model="showTextCompareDialog" />

    <ImportExportDialog
      v-model="showImportExportDialog"
      :categories="categories"
      :phrases="phrases"
      :categories-count="categories.length"
      :phrases-count="phrases.length"
      @import-data="handleImportData"
    />
  </div>
</template>

<script setup>
// TODO 问题55：prop drilling - categories 和 phrases 通过多层 props 透传到
// PhraseDialog -> PhraseEditorList -> PhraseEditorCard。
// 后续应改为 provide/inject 模式：在此处 provide('categories', categories) 和
// provide('phrases', phrases)，在 PhraseEditorCard 中 inject。
// 这需要修改 PhraseDialog 和 PhraseEditorList，需谨慎操作确保不破坏现有功能。
import { onMounted, onUnmounted, computed, ref, nextTick, watch } from 'vue'
import { invoke } from '@tauri-apps/api/core'
import { getCurrentWindow } from '@tauri-apps/api/window'
import { listen } from '@tauri-apps/api/event'
import { t } from './i18n'
import logger from './utils/logger.js'
import { isInputElement } from './utils/domUtils.js'

import TitleBar from './components/TitleBar.vue'
import ScratchpadView from './components/ScratchpadView.vue'
import CategoryPanel from './components/CategoryPanel.vue'
import PhrasePanel from './components/PhrasePanel.vue'
import StatusBar from './components/StatusBar.vue'
import ContextMenu from './components/ContextMenu.vue'
import DailyQuoteBar from './components/DailyQuoteBar.vue'
import BatchCategoryDialog from './components/dialogs/BatchCategoryDialog.vue'
import SettingsDialog from './components/dialogs/SettingsDialog.vue'
import AboutDialog from './components/dialogs/AboutDialog.vue'
import PasswordGeneratorDialog from './components/dialogs/PasswordGeneratorDialog.vue'
import CategoryDialog from './components/dialogs/CategoryDialog.vue'
import PhraseDialog from './components/dialogs/PhraseDialog.vue'
import InputDialog from './components/dialogs/InputDialog.vue'
import BatchAddDialog from './components/dialogs/BatchAddDialog.vue'
import BatchEditDialog from './components/dialogs/BatchEditDialog.vue'
import PhraseSortDialog from './components/dialogs/PhraseSortDialog.vue'
import TranslateDialog from './components/dialogs/TranslateDialog.vue'
import JsonFormatDialog from './components/dialogs/JsonFormatDialog.vue'
import XmlFormatDialog from './components/dialogs/XmlFormatDialog.vue'
import TextCompareDialog from './components/dialogs/TextCompareDialog.vue'
import ImportExportDialog from './components/dialogs/ImportExportDialog.vue'

import { useAppState } from './composables/useAppState.js'
import { useCategory } from './composables/useCategory.js'
import { usePhrase } from './composables/usePhrase.js'
import { useContextMenu } from './composables/useContextMenu.js'
import { useTheme } from './composables/useTheme.js'
import { useImportExport } from './composables/useImportExport.js'
import { ToastProvider, setToastProviderRef } from './components/ui/toast'
import { useDrag } from './composables/useDrag.js'
import { useDialog } from './composables/useDialog.js'
import { useOutput } from './composables/useOutput.js'
import { useFocusable } from './composables/useFocusable.js'
import { useKeyboardShortcuts } from './composables/useKeyboardShortcuts.js'
import { useToast } from './components/ui/toast'
import { handleInvokeError } from './utils/errorHandler.js'
import { autoBackup, getDefaultBackupDir } from './utils/phraseImportExport.js'

const toast = useToast()

const {
  categories,
  phrases,
  selectedCategoryId,
  searchQuery,
  settings,
  currentTheme,
  currentCategoryName,
  filteredPhrases,
  isTauri,
  defaultCategoryId,
  dynamicVariableNames,
  isLoading,
  loadError,
  loadData,
  selectCategory,
  selectDefaultCategory,
  togglePin,
  hideWindow,
  applyWindowOpacity,
  setDefaultCategory,
} = useAppState()

const dailyQuotes = computed(() => [...new Set(String(settings.value.daily_quote || '')
  // 以单独一行的 --- 分隔语录，保留每条语录内部的换行。
  .split(/(?:^|\r?\n)[\t ]*---[\t ]*(?=\r?\n|$)/)
  .map(item => item.trim())
  .filter(Boolean))])
const currentDailyQuote = ref('')

const refreshDailyQuote = () => {
  const quotes = dailyQuotes.value
  if (!quotes.length) {
    currentDailyQuote.value = ''
    return
  }
  if (quotes.length === 1) {
    currentDailyQuote.value = quotes[0]
    return
  }
  const candidates = quotes.filter(item => item !== currentDailyQuote.value)
  currentDailyQuote.value = candidates[Math.floor(Math.random() * candidates.length)]
}

watch(() => settings.value.daily_quote, refreshDailyQuote, { immediate: true })

const handleReloadData = async () => {
  if (isLoading.value) return
  try {
    if (isTauri) {
      await invoke('reload_config')
      await invoke('refresh_phrase_shortcuts')
    }
    await loadData()
  } catch (error) {
    logger.error('重新读取 config.json 失败:', error)
    toast.error(t('ux.reloadFailed'))
    return
  }
  if (loadError.value) toast.error(t('ux.reloadFailed'))
  else toast.success(t('ux.reloadSuccess'))
}

const {
  leftPanelWidth,
  isCategoryCollapsed,
  startDrag,
  handleCategoryCollapse,
} = useDrag()

const {
  handleSettingsChange,
} = useTheme(settings, applyWindowOpacity)

const {
  showPhraseContextMenu,
  showCategoryContextMenu,
  contextMenuPosition,
  showPhraseContextMenuHandler,
  showCategoryContextMenuHandler,
  hideAllContextMenus,
} = useContextMenu(settings, isTauri)

const {
  contextMenuPhrase,
  deletePhrase,
  handlePhraseConfirm,
  togglePhraseHidden,
  setContextMenuPhrase,
  handleBatchEditUpdated,
  handleBatchEditAdded,
} = usePhrase(phrases, filteredPhrases, settings, isTauri)

const {
  contextMenuCategory,
  deleteCategory,
  handleCategoryConfirm,
  setContextMenuCategory,
} = useCategory(categories, phrases, selectedCategoryId, isTauri)

const {
  showSettingsDialog,
  showAboutDialog,
  showPasswordGeneratorDialog,
  showTranslateDialog,
  showJsonFormatDialog,
  showXmlFormatDialog,
  showTextCompareDialog,
  showCategoryDialog,
  showPhraseDialog,
  showBatchAddDialog,
  showBatchEditDialog,
  showBatchCategoryDialog,
  showPhraseSortDialog,
  showImportExportDialog,
  showInputDialog,
  categoryDialogMode,
  editingCategoryName,
  editingCategory,
  phraseDialogMode,
  editingPhraseData,
  inputDialogPrompt,
  inputDialogDefault,
  showUserInput,
  handleInputConfirm,
  handleInputCancel,
  openCategoryDialog,
  openPhraseDialog,
  handlePasswordGeneratorAddPhrase,
} = useDialog()

const effectiveDefaultCategoryId = computed(() => {
  if (selectedCategoryId.value === '' || selectedCategoryId.value === 'uncategorized') {
    return null
  }
  return selectedCategoryId.value
})

// 统一对话框开启状态判断：替代原本散落在 watch/blur/focusout 三处的重复枚举
// 新增对话框时只需在此处添加，避免遗漏
const anyDialogOpen = computed(() =>
  showPhraseDialog.value || showCategoryDialog.value ||
  showSettingsDialog.value || showBatchAddDialog.value || showBatchEditDialog.value ||
  showBatchCategoryDialog.value ||
  showPhraseSortDialog.value ||
  showImportExportDialog.value || showInputDialog.value || showAboutDialog.value ||
  showPasswordGeneratorDialog.value || showTranslateDialog.value ||
  showXmlFormatDialog.value || showJsonFormatDialog.value || showScratchpad.value
  || showTextCompareDialog.value
)

const {
  executingPhraseIds,
  successfulPhraseIds,
  outputPhrase,
  outputContentItemByIndexWithoutAfterExecute,
  outputAllContentItemsWithAfterExecute,
  outputAllContentItemsWithoutAfterExecute,
  handleCopyPhrase,
  handleOutputAll,
} = useOutput(
  settings,
  isTauri,
  phrases,
  showUserInput,
  dynamicVariableNames,
  hideWindowWithCleanup,
)

const {
  enableFocus,
  disableFocus,
  resetFocusableState,
} = useFocusable()

// 问题45：从 App.vue 提取导入导出逻辑到 useImportExport composable
const { handleImportData } = useImportExport(categories, phrases, isTauri)
const handleRestoreBackup = async (payload) => {
  if (payload.mode !== 'replace') return handleImportData(payload)
  const backupDir = await getDefaultBackupDir()
  const safetyBackup = await autoBackup(backupDir, categories.value, phrases.value)
  if (!safetyBackup.success) throw new Error('无法创建恢复前安全备份')
  await invoke('replace_user_content', { categories: payload.categories, phrases: payload.phrases })
  await loadData()
}

const showSearch = ref(false)
const searchInputRef = ref(null)
const focusedPhraseIndex = ref(-1)
const showScratchpad = ref(false)

// 对话框打开时启用窗口焦点，确保 Radix UI Dialog 的焦点陷阱和按钮交互正常工作
// 对话框全部关闭时主动禁用焦点（原实现仅依赖 focusout 兜底，关闭路径脆弱）
watch([
  () => showPhraseDialog.value,
  () => showCategoryDialog.value,
  () => showSettingsDialog.value,
  () => showBatchAddDialog.value,
  () => showBatchEditDialog.value,
  () => showBatchCategoryDialog.value,
  () => showPhraseSortDialog.value,
  () => showImportExportDialog.value,
  () => showInputDialog.value,
  () => showAboutDialog.value,
  () => showPasswordGeneratorDialog.value,
  () => showTranslateDialog.value,
  () => showXmlFormatDialog.value,
  () => showJsonFormatDialog.value,
  () => showScratchpad.value,
  () => showTextCompareDialog.value,
], () => {
  if (anyDialogOpen.value) {
    enableFocus()
  } else {
    disableFocus()
  }
})

// PhraseDialog confirm 事件处理
const handlePhraseDialogConfirm = async (data) => {  logger.info('[App] PhraseDialog confirm 触发')
  try {
    // 修复：phraseDialogMode / editingPhraseData 是 ref，在 <script setup> 的 JS 代码中
    // 访问不会自动解包；不解包会导致 usePhrase.handlePhraseConfirm 中 mode === 'edit'
    // 恒为 false，编辑保存被当作新增处理（生成新 UUID 新建短语而非更新原短语）
    const success = await handlePhraseConfirm(data, phraseDialogMode.value, editingPhraseData.value)
    logger.info('[App] handlePhraseConfirm 返回:', success)
    if (success) {
      showPhraseDialog.value = false
    }
  } catch (e) {
    logger.error('[App] handlePhraseConfirm 异常:', e)
  }
}

// PhraseSortDialog saved 事件处理：用排序后的列表替换当前短语列表
const handlePhraseSortSaved = (reordered) => {
  phrases.value = reordered
  toast.success(t('phraseSort.saved'))
}

const handleSearch = () => {
  showSearch.value = true
  enableFocus().then(() => nextTick(() => {
    searchInputRef.value?.focus()
  }))
}

const handleNavigateUp = () => {
  if (filteredPhrases.value.length === 0) return
  if (focusedPhraseIndex.value <= 0) {
    focusedPhraseIndex.value = filteredPhrases.value.length - 1
  } else {
    focusedPhraseIndex.value--
  }
}

const handleNavigateDown = () => {
  if (filteredPhrases.value.length === 0) return
  if (focusedPhraseIndex.value >= filteredPhrases.value.length - 1) {
    focusedPhraseIndex.value = 0
  } else {
    focusedPhraseIndex.value++
  }
}

const getFocusedPhrase = () => {
  if (focusedPhraseIndex.value < 0 || focusedPhraseIndex.value >= filteredPhrases.value.length) {
    return null
  }
  return filteredPhrases.value[focusedPhraseIndex.value]
}

const handleOutputFocused = () => {
  const phrase = getFocusedPhrase()
  if (phrase) {
    outputAllContentItemsWithAfterExecute(phrase)
  }
}

const handleCopyFocused = () => {
  const phrase = getFocusedPhrase()
  if (phrase) {
    handleCopyPhrase(phrase)
  }
}

const handleEditFocused = () => {
  const phrase = getFocusedPhrase()
  if (phrase) {
    openPhraseDialog('edit', phrase)
  }
}

const handleDeleteFocused = () => {
  const phrase = getFocusedPhrase()
  if (phrase) {
    deletePhrase(phrase.id)
  }
}

const handleOutputAllFocused = () => {
  const phrase = getFocusedPhrase()
  if (phrase) {
    outputAllContentItemsWithoutAfterExecute(phrase)
  }
}

const handleOutputFocusedWithoutAfterExecute = () => {
  const phrase = getFocusedPhrase()
  if (phrase) {
    outputContentItemByIndexWithoutAfterExecute(phrase, 0)
  }
}

const handleNavigateHome = () => {
  if (filteredPhrases.value.length === 0) return
  focusedPhraseIndex.value = 0
}

const handleNavigateEnd = () => {
  if (filteredPhrases.value.length === 0) return
  focusedPhraseIndex.value = filteredPhrases.value.length - 1
}

const handlePageUp = () => {
  if (filteredPhrases.value.length === 0) return
  const pageSize = 10
  focusedPhraseIndex.value = Math.max(0, focusedPhraseIndex.value - pageSize)
}

const handlePageDown = () => {
  if (filteredPhrases.value.length === 0) return
  const pageSize = 10
  focusedPhraseIndex.value = Math.min(filteredPhrases.value.length - 1, focusedPhraseIndex.value + pageSize)
}

const handleQuickOutput = (index) => {
  if (index < 0 || index >= filteredPhrases.value.length) return
  const phrase = filteredPhrases.value[index]
  if (phrase) {
    outputAllContentItemsWithAfterExecute(phrase)
  }
}

const handleDuplicateFocused = () => {
  const phrase = getFocusedPhrase()
  if (phrase) {
    // 克隆短语：创建一个新短语，内容与当前短语相同
    openPhraseDialog('add', { ...phrase, id: undefined, name: phrase.name + ' (副本)' })
  }
}

const handlePreview = () => {
  const phrase = getFocusedPhrase()
  if (phrase) {
    // 预览短语内容：复制到剪贴板但不输出
    handleCopyPhrase(phrase)
  }
}

// 隐藏窗口并清理相关状态
// 修复1：窗口隐藏时清理上下文菜单状态，避免下次唤出时菜单遮罩残留遮挡界面
// 修复2：窗口隐藏时同步重置 isFocusable 状态，避免残留为 true 导致下次唤出后
//        enableFocus 提前返回（isFocusable.value === focusable），输入框无法获得焦点
async function hideWindowWithCleanup(reason = 'manual') {
  logger.debug('[Window] 统一隐藏窗口:', reason)
  hideAllContextMenus(null, setContextMenuPhrase, setContextMenuCategory)
  // 立即重置前端 isFocusable 状态（不调用 IPC）
  // 后端 show_window_at_cursor 会调用 set_focusable(false)，这里同步前端状态
  resetFocusableState()
  await hideWindow()
}

const handleEscape = () => {
  // 关闭搜索、关闭菜单、隐藏窗口
  if (showSearch.value) {
    showSearch.value = false
    return
  }
  hideWindowWithCleanup()
}

const handleNextCategory = () => {
  if (categories.value.length === 0) return
  const currentIdx = categories.value.findIndex(c => c.id === selectedCategoryId.value)
  const nextIdx = currentIdx < categories.value.length - 1 ? currentIdx + 1 : 0
  selectCategory(categories.value[nextIdx].id)
}

const handlePrevCategory = () => {
  if (categories.value.length === 0) return
  const currentIdx = categories.value.findIndex(c => c.id === selectedCategoryId.value)
  const prevIdx = currentIdx > 0 ? currentIdx - 1 : categories.value.length - 1
  selectCategory(categories.value[prevIdx].id)
}

useKeyboardShortcuts({
  onNavigateUp: handleNavigateUp,
  onNavigateDown: handleNavigateDown,
  onOutput: handleOutputFocused,
  onCopy: handleCopyFocused,
  onEdit: handleEditFocused,
  onDelete: handleDeleteFocused,
  onNewPhrase: () => openPhraseDialog('add'),
  onSearch: handleSearch,
  onTogglePin: togglePin,
  onOutputAll: handleOutputAllFocused,
  onOutputWithoutAfterExecute: handleOutputFocusedWithoutAfterExecute,
  onEscape: handleEscape,
  onNavigateHome: handleNavigateHome,
  onNavigateEnd: handleNavigateEnd,
  onPageUp: handlePageUp,
  onPageDown: handlePageDown,
  onQuickOutput1: () => handleQuickOutput(0),
  onQuickOutput2: () => handleQuickOutput(1),
  onQuickOutput3: () => handleQuickOutput(2),
  onQuickOutput4: () => handleQuickOutput(3),
  onQuickOutput5: () => handleQuickOutput(4),
  onQuickOutput6: () => handleQuickOutput(5),
  onQuickOutput7: () => handleQuickOutput(6),
  onQuickOutput8: () => handleQuickOutput(7),
  onQuickOutput9: () => handleQuickOutput(8),
  onDuplicate: handleDuplicateFocused,
  onSettings: () => { showSettingsDialog.value = true },
  onPreview: handlePreview,
  onNextCategory: handleNextCategory,
  onPrevCategory: handlePrevCategory,
  onToggleSearch: handleSearch,
})

let unlistenWindowShown = null
let unlistenRequestHide = null
let unlistenWindowActivation = null
let unlistenWindowToggle = null

const activateToolWindow = async () => {
  if (!anyDialogOpen.value) return
  await enableFocus()
  const currentWindow = getCurrentWindow()
  await currentWindow.unminimize().catch(() => {})
  await currentWindow.show().catch(() => {})
  await currentWindow.setFocus().catch(error => logger.warn('[Window] 激活工具窗口失败:', error))
}

const handleWindowToggleRequest = async () => {
  // 主短语页本来就是不可聚焦窗口，document.hasFocus() 不能用于判断它是否
  // 位于前台：只要已显示，再按主快捷键就应隐藏。
  if (!anyDialogOpen.value) {
    await hideWindowWithCleanup('hotkey')
    return
  }

  // 工具页可聚焦。若焦点在其他程序，第一次按快捷键负责恢复并置前；
  // 工具页已经在前台时，再按快捷键才隐藏整个窗口。
  if (!document.hasFocus()) {
    await activateToolWindow()
    return
  }

  await hideWindowWithCleanup('hotkey')
}

// 定义具名函数，确保添加和移除时使用同一个函数引用
const handleDocumentClick = (e) => {
  const target = e.target
  const contextMenuOverlay = document.querySelector('.context-menu-overlay')
  const contextMenu = document.querySelector('.context-menu')
  if (contextMenuOverlay && contextMenuOverlay.contains(target)) {
    return
  }
  if (contextMenu && contextMenu.contains(target)) {
    return
  }
  hideAllContextMenus(null, setContextMenuPhrase, setContextMenuCategory)
}

const handleCategoryDelete = () => {
  const categoryId = contextMenuCategory.value?.id
  hideAllContextMenus(null, setContextMenuPhrase, setContextMenuCategory)
  if (categoryId) {
    deleteCategory(categoryId)
  }
}

const handleSetDefaultCategory = async () => {
  const categoryId = contextMenuCategory.value?.id
  hideAllContextMenus(null, setContextMenuPhrase, setContextMenuCategory)
  if (categoryId !== undefined) {
    // 如果当前分类已经是默认分类，则取消默认分类（设置为空字符串）
    if (categoryId === defaultCategoryId.value) {
      await setDefaultCategory('')
    } else {
      await setDefaultCategory(categoryId)
    }
  }
}

const handleCategoryEdit = () => {
  const category = contextMenuCategory.value ? { ...contextMenuCategory.value } : null
  hideAllContextMenus(null, setContextMenuPhrase, setContextMenuCategory)
  openCategoryDialog('edit', category)
}

const handlePhraseContextMenuEdit = () => {
  const phrase = contextMenuPhrase.value ? { ...contextMenuPhrase.value } : null
  hideAllContextMenus(null, setContextMenuPhrase, setContextMenuCategory)
  openPhraseDialog('edit', phrase)
}

const handleToggleFavorite = async (phrase) => {
  if (!phrase) return
  const ids = [...new Set(phrase.category_ids || (phrase.category_id ? [phrase.category_id] : []))]
  const index = ids.indexOf('favorite')
  if (index >= 0) ids.splice(index, 1)
  else ids.unshift('favorite')
  try {
    await invoke('update_phrase', { phraseId: phrase.id, categoryIds: ids })
    phrase.category_ids = ids
    phrase.category_id = ids[0] || ''
    toast.success(index >= 0 ? t('phrase.removedFavorite') : t('phrase.addedFavorite'))
  } catch (error) {
    handleInvokeError(error, t('phrase.favoriteUpdateFailed'))
  } finally {
    hideAllContextMenus(null, setContextMenuPhrase, setContextMenuCategory)
  }
}

const handleBatchCategoryApplied = changes => {
  const byId = new Map(changes.map(change => [change.id, change.categoryIds]))
  for (const phrase of phrases.value) {
    const ids = byId.get(phrase.id)
    if (!ids) continue
    phrase.category_ids = ids
    phrase.category_id = ids[0] || ''
  }
}

// M41：提取路径解析逻辑，handlePreviewImage 与 handleOpenFileInApp 共用
const extractPathsFromPhrase = (phrase) => {
  if (!phrase) return []
  const content = phrase.content
  const contentArray = Array.isArray(content) ? content : [content]
  const paths = []
  for (const item of contentArray) {
    const text = typeof item === 'object' ? (item.text ?? '') : (item ?? '')
    if (text) {
      paths.push(...text.split(';').filter(p => p.trim()))
    }
  }
  return paths
}

const handlePreviewImage = () => {
  if (!contextMenuPhrase.value) return
  const paths = extractPathsFromPhrase(contextMenuPhrase.value)
  if (paths.length > 0) {
    window.open(paths[0], '_blank')
  }
  hideAllContextMenus(null, setContextMenuPhrase, setContextMenuCategory)
}

// 问题10：处理 ContextMenu 的 open-file 事件，调用后端 open_file 命令打开文件
const handleOpenFileInApp = async () => {
  if (!contextMenuPhrase.value) return
  const paths = extractPathsFromPhrase(contextMenuPhrase.value)
  if (paths.length === 0) {
    toast.warning(t('phraseStatus.fileEmpty'))
    hideAllContextMenus(null, setContextMenuPhrase, setContextMenuCategory)
    return
  }
  if (isTauri) {
    try {
      const success = await invoke('open_file', { path: paths[0] })
      if (!success) {
        toast.error(t('phraseStatus.openFailed'))
      }
    } catch (error) {
      handleInvokeError(error, t('phraseStatus.openFailed'))
    }
  } else {
    window.open(paths[0], '_blank')
  }
  hideAllContextMenus(null, setContextMenuPhrase, setContextMenuCategory)
}

const toastProviderRef = ref(null)

onMounted(async () => {
  // 设置 ToastProvider 引用，使 useToast 可以正常工作
  if (toastProviderRef.value) {
    setToastProviderRef(toastProviderRef.value)
  }

  // 业务权限系统已移除：仅加载应用数据
  await loadData()

  // 启动时自动备份（仅在 Tauri 环境；备份目录固定为数据目录下的 backups 文件夹）
  if (isTauri) {
    try {
      const backupDir = await getDefaultBackupDir()
      if (backupDir) {
        const result = await autoBackup(backupDir, categories.value, phrases.value)
        if (result.success) {
          logger.info('[App] 启动自动备份成功')
        } else if (result.message) {
          logger.warn('[App] 启动自动备份跳过:', result.message)
        }
      }
    } catch (error) {
      logger.error('[App] 启动自动备份失败:', error)
    }
  }

  // 立即应用主题，避免首屏闪烁
  const htmlElement = document.documentElement
  const bodyElement = document.body
  const currentTheme = settings.value.theme_name || 'dark'
  // 主题清理列表须与 useTheme.js 保持一致（保留 4 个主题：dark/forest/twilight/deepsea）
  const themeClasses = ['theme-dark', 'theme-forest', 'theme-twilight', 'theme-deepsea']
  htmlElement.classList.remove(...themeClasses)
  htmlElement.classList.add(`theme-${currentTheme}`)
  // 同步设置 body 的 theme class，确保 DialogPortal 传送到 body 下的内容也能继承主题 CSS 变量
  bodyElement.classList.remove(...themeClasses)
  bodyElement.classList.add(`theme-${currentTheme}`)

  // 窗口透明度延迟到下一帧应用，避免阻塞首屏渲染
  // （applyWindowOpacity 同步遍历 DOM + getComputedStyle，开销较大）
  if (settings.value.window_opacity !== undefined && applyWindowOpacity) {
    requestAnimationFrame(() => {
      applyWindowOpacity(settings.value.window_opacity)
    })
  }

  document.addEventListener('click', handleDocumentClick)

  document.addEventListener('mousedown', handleMouseDown, true)
  document.addEventListener('focusin', handleFocusIn, true)

  unlistenWindowShown = await listen('window-shown', async () => {
    refreshDailyQuote()
    selectDefaultCategory()
    // 兜底：重置 isFocusable 状态，确保与后端 set_focusable(false) 一致
    // 即使 hideWindowWithCleanup 已重置，这里防止其他路径（如托盘点击）未重置的情况
    resetFocusableState()
    await activateToolWindow()
  })

  // 快捷键、鼠标中键与托盘触发的隐藏统一交给前端清理状态。
  unlistenRequestHide = await listen('request-window-hide', (event) => {
    hideWindowWithCleanup(event.payload || 'toggle')
  })

  unlistenWindowActivation = await listen('window-activation-requested', activateToolWindow)
  unlistenWindowToggle = await listen('window-toggle-requested', handleWindowToggleRequest)

})

onUnmounted(() => {
  document.removeEventListener('click', handleDocumentClick)
  document.removeEventListener('mousedown', handleMouseDown, true)
  document.removeEventListener('focusin', handleFocusIn, true)

  if (unlistenWindowShown) {
    unlistenWindowShown()
  }

  if (unlistenRequestHide) {
    unlistenRequestHide()
  }

  if (unlistenWindowActivation) {
    unlistenWindowActivation()
  }
  if (unlistenWindowToggle) {
    unlistenWindowToggle()
  }
})

// 处理鼠标按下事件（在点击输入框时提前启用焦点）
const handleMouseDown = (e) => {
  if (e.button !== 0) return
  const target = e.target

  // 检查是否点击的是输入元素
  if (isInputElement(target)) {
    // 启用窗口焦点，IPC 完成后主动聚焦目标输入元素
    // 修复"双击聚焦"问题：enableFocus 是异步 IPC，浏览器在 mousedown 时尝试聚焦
    // 会因窗口仍为 set_focusable(false) 而失败，需要在 IPC 完成后补发 focus
    enableFocus().then(() => {
      if (isInputElement(target) && document.contains(target)) {
        target.focus()
      }
    })
  }
}

// 处理焦点进入事件
const handleFocusIn = (e) => {
  if (isInputElement(e.target)) {
    enableFocus()
  }
}
</script>

<style scoped>
.search-bar {
  display: flex;
  align-items: center;
  gap: var(--spacing-sm);
  padding: var(--spacing-sm) var(--spacing-md);
  background-color: var(--bg-color);
  border-bottom: 1px solid var(--border-color);
}

.phrase-list-container {
  flex: 1;
  display: flex;
  overflow: hidden;
}

.search-input {
  flex: 1;
  padding: var(--spacing-sm) var(--spacing-md);
  border: 1px solid var(--border-color);
  border-radius: var(--border-radius-small);
  background-color: var(--input-bg);
  color: var(--fg-color);
  font-size: var(--font-size-md);
  outline: none;
  transition: border-color var(--transition-fast);
}

.search-input:focus-visible {
  border-color: var(--accent-color);
}

.search-hint {
  font-size: var(--font-size-xs);
  color: var(--text-secondary);
  white-space: nowrap;
  overflow: hidden;
  text-overflow: ellipsis;
  flex-shrink: 0;
  max-width: 40%;
}

.splitter {
  display: flex;
  flex: 1;
  overflow: hidden;
}

.left-panel {
  flex-shrink: 0;
  min-width: 0;
  overflow: hidden;
  transition: width var(--transition-slow);
}

.right-panel {
  flex: 1;
  min-width: 0;
  overflow: hidden;
  display: flex;
  flex-direction: column;
  transition: width var(--transition-slow);
}

.splitter-handle {
  width: 6px;
  background-color: var(--border-color);
  cursor: col-resize;
  flex-shrink: 0;
  transition: background-color var(--transition-normal), transform var(--transition-normal);
  position: relative;
  overflow: hidden;
}

.splitter-handle:hover {
  background-color: var(--accent-color);
  transform: scaleX(1.5);
}

.splitter-handle:active {
  background-color: var(--accent-color-hover);
  transform: scaleX(2);
}

/* 全局动画效果 */
.fade-enter-active,
.fade-leave-active {
  transition: opacity var(--transition-normal);
}

.fade-enter-from,
.fade-leave-to {
  opacity: 0;
}

.slide-up-enter-active,
.slide-up-leave-active {
  transition: opacity var(--transition-normal), transform var(--transition-normal);
}

.slide-up-enter-from {
  transform: translateY(20px);
  opacity: 0;
}

.slide-up-leave-to {
  transform: translateY(-20px);
  opacity: 0;
}

.slide-in-enter-active,
.slide-in-leave-active {
  transition: opacity var(--transition-normal), transform var(--transition-normal);
}

.slide-in-enter-from {
  transform: translateX(-20px);
  opacity: 0;
}

.slide-in-leave-to {
  transform: translateX(20px);
  opacity: 0;
}
</style>
