import { ref } from 'vue'
import { invoke } from '@tauri-apps/api/core'
import { useToast } from '@/components/ui/toast'
import { t } from '@/i18n'
import {
  copyToClipboard,
  getContentAtIndex,
  getAllContentItemsText
} from '../utils/phraseActions.js'

/**
 * 上下文菜单 composable
 * 问题48：参数统一为只接受函数（setter），移除所有 typeof === 'function' 判断。
 * 调用方需传入 setter 函数，如 (v) => contextMenuPhrase.value = v。
 */
export function useContextMenu(settings, isTauri) {
  const toast = useToast()
  const showPhraseContextMenu = ref(false)
  const showCategoryContextMenu = ref(false)
  const contextMenuPosition = ref({ x: 0, y: 0 })

  /**
   * 显示短语上下文菜单
   * @param {Event} e - 触发事件
   * @param {Object} phrase - 短语对象
   * @param {Function} setContextMenuPhrase - 设置 contextMenuPhrase 的 setter 函数
   */
  const showPhraseContextMenuHandler = (e, phrase, setContextMenuPhrase) => {
    // 关闭分类菜单（如果有的话）
    showCategoryContextMenu.value = false

    // 问题48：直接调用 setter 函数，不再支持 ref 参数
    setContextMenuPhrase(phrase)

    // 更新菜单位置
    contextMenuPosition.value = { x: e.clientX, y: e.clientY }

    // 显示菜单（如果已经显示，这不会有副作用，只是确保菜单处于显示状态）
    showPhraseContextMenu.value = true
  }

  /**
   * 显示分类上下文菜单
   * @param {Event} e - 触发事件
   * @param {Object} category - 分类对象
   * @param {Function} setContextMenuCategory - 设置 contextMenuCategory 的 setter 函数
   */
  const showCategoryContextMenuHandler = (e, category, setContextMenuCategory) => {
    if (category.id === '' || category.id === 'uncategorized') return
    hideAllContextMenus()
    // 问题48：直接调用 setter 函数
    setContextMenuCategory(category)
    contextMenuPosition.value = { x: e.clientX, y: e.clientY }
    showCategoryContextMenu.value = true
  }

  /**
   * 隐藏所有上下文菜单
   * 支持两种调用方式：
   * 1. 对象参数（推荐）：hideAllContextMenus({ setContextMenuPhrase, setContextMenuCategory })
   * 2. 兼容旧调用：hideAllContextMenus(null, setContextMenuPhrase, setContextMenuCategory)
   * 3. 无参数：hideAllContextMenus()（仅隐藏菜单，不清理外部状态）
   * @param {Object|null} [firstArg] - 选项对象或旧调用的 null 占位符
   * @param {...Function} [rest] - 兼容旧调用的 setter 参数
   */
  const hideAllContextMenus = (firstArg = null, ...rest) => {
    let setContextMenuPhrase = null
    let setContextMenuCategory = null

    // 支持对象参数解构：hideAllContextMenus({ setContextMenuPhrase, setContextMenuCategory })
    if (firstArg && typeof firstArg === 'object') {
      setContextMenuPhrase = firstArg.setContextMenuPhrase ?? null
      setContextMenuCategory = firstArg.setContextMenuCategory ?? null
    } else {
      // 兼容旧调用：hideAllContextMenus(null, setContextMenuPhrase, setContextMenuCategory)
      setContextMenuPhrase = rest[0] ?? null
      setContextMenuCategory = rest[1] ?? null
    }

    showPhraseContextMenu.value = false
    showCategoryContextMenu.value = false
    if (setContextMenuPhrase) {
      setContextMenuPhrase(null)
    }
    if (setContextMenuCategory) {
      setContextMenuCategory(null)
    }
  }

  const outputContextMenuPhrase = (contextMenuPhrase, outputPhraseFn) => {
    if (contextMenuPhrase.value) {
      outputPhraseFn(contextMenuPhrase.value)
    }
  }

  const handleCopyContent = async (index, contextMenuPhrase) => {
    if (!isTauri || !contextMenuPhrase.value) return

    const content = getContentAtIndex(contextMenuPhrase.value, index)
    const phraseType = contextMenuPhrase.value.type || 'text'

    await copyToClipboard({
      content,
      phraseType,
      processUserInputs: null
    })
  }

  const handleCopyAllContentItems = async (contextMenuPhrase) => {
    if (!isTauri || !contextMenuPhrase.value) return

    const content = getAllContentItemsText(contextMenuPhrase.value)
    const phraseType = contextMenuPhrase.value.type || 'text'

    await copyToClipboard({
      content,
      phraseType,
      processUserInputs: null
    })
  }

  const handleOpenFileLocation = async (contextMenuPhrase) => {
    if (!isTauri || !contextMenuPhrase.value) return

    const contentArray = Array.isArray(contextMenuPhrase.value.content)
      ? contextMenuPhrase.value.content
      : [contextMenuPhrase.value.content]

    const content = contentArray[0] || ''
    const paths = content.split(';').map(p => p.trim()).filter(p => p)
    const filePath = paths[0] || ''

    if (!filePath) {
      toast.warning(t('phrase.fileEmpty'))
      return
    }

    try {
      const success = await invoke('open_file_location', { path: filePath })
      if (!success) {
        toast.error(t('phrase.openFailed'))
      }
    } catch (error) {
      toast.error(t('phrase.openFailed') + ': ' + error)
    }
  }

  const handleOpenFile = async (contextMenuPhrase) => {
    if (!isTauri || !contextMenuPhrase.value) return

    const contentArray = Array.isArray(contextMenuPhrase.value.content)
      ? contextMenuPhrase.value.content
      : [contextMenuPhrase.value.content]

    const content = contentArray[0] || ''
    const paths = content.split(';').map(p => p.trim()).filter(p => p)
    const filePath = paths[0] || ''

    if (!filePath) {
      toast.warning(t('phrase.fileEmpty'))
      return
    }

    try {
      const success = await invoke('open_file', { path: filePath })
      if (!success) {
        toast.error(t('phrase.openFailed'))
      }
    } catch (error) {
      toast.error(t('phrase.openFailed') + ': ' + error)
    }
  }

  return {
    showPhraseContextMenu,
    showCategoryContextMenu,
    contextMenuPosition,
    showPhraseContextMenuHandler,
    showCategoryContextMenuHandler,
    hideAllContextMenus,
    outputContextMenuPhrase,
    handleCopyContent,
    handleCopyAllContentItems,
    handleOpenFileLocation,
    handleOpenFile,
  }
}
