import { ref, onMounted, onUnmounted } from 'vue'
import { isInputElement } from '../utils/domUtils.js'

export function useKeyboardShortcuts({
  onNavigateUp,
  onNavigateDown,
  onOutput,
  onCopy,
  onEdit,
  onDelete,
  onNewPhrase,
  onSearch,
  onTogglePin,
  onOutputAll,
  onOutputWithoutAfterExecute,
  onEscape,
  onNavigateHome,
  onNavigateEnd,
  onPageUp,
  onPageDown,
  onQuickOutput1,
  onQuickOutput2,
  onQuickOutput3,
  onQuickOutput4,
  onQuickOutput5,
  onQuickOutput6,
  onQuickOutput7,
  onQuickOutput8,
  onQuickOutput9,
  onDuplicate,
  onSettings,
  onPreview,
  onNextCategory,
  onPrevCategory,
  onToggleSearch,
}) {
  const shortcutsEnabled = ref(true)

  const handleKeyDown = (e) => {
    if (!shortcutsEnabled.value) return

    const target = e.target
    const inInput = isInputElement(target)
    const ctrlOrMeta = e.ctrlKey || e.metaKey
    const shift = e.shiftKey
    const alt = e.altKey

    // Esc: 在输入框中也生效（关闭搜索等）
    if (e.key === 'Escape' && !ctrlOrMeta && !shift && !alt) {
      e.preventDefault()
      if (onEscape) onEscape()
      return
    }

    // 输入框中不响应以下快捷键
    if (inInput) return

    // ↑/↓ 导航
    if (e.key === 'ArrowUp' && !ctrlOrMeta && !shift && !alt) {
      e.preventDefault()
      if (onNavigateUp) onNavigateUp()
      return
    }

    if (e.key === 'ArrowDown' && !ctrlOrMeta && !shift && !alt) {
      e.preventDefault()
      if (onNavigateDown) onNavigateDown()
      return
    }

    // Home/End 跳到首项/末项
    if (e.key === 'Home' && !ctrlOrMeta && !shift && !alt) {
      e.preventDefault()
      if (onNavigateHome) onNavigateHome()
      return
    }

    if (e.key === 'End' && !ctrlOrMeta && !shift && !alt) {
      e.preventDefault()
      if (onNavigateEnd) onNavigateEnd()
      return
    }

    // PageUp/PageDown 翻页
    if (e.key === 'PageUp' && !ctrlOrMeta && !shift && !alt) {
      e.preventDefault()
      if (onPageUp) onPageUp()
      return
    }

    if (e.key === 'PageDown' && !ctrlOrMeta && !shift && !alt) {
      e.preventDefault()
      if (onPageDown) onPageDown()
      return
    }

    // Enter 输出
    if (e.key === 'Enter' && !ctrlOrMeta && !shift && !alt) {
      e.preventDefault()
      if (onOutput) onOutput()
      return
    }

    if (e.key === 'Enter' && ctrlOrMeta && !shift && !alt) {
      e.preventDefault()
      if (onOutputWithoutAfterExecute) onOutputWithoutAfterExecute()
      return
    }

    if (e.key === 'Enter' && shift && !ctrlOrMeta && !alt) {
      e.preventDefault()
      if (onOutputAll) onOutputAll()
      return
    }

    // 空格 预览短语
    if (e.key === ' ' && !ctrlOrMeta && !shift && !alt) {
      e.preventDefault()
      if (onPreview) onPreview()
      return
    }

    // Ctrl+1~9 快速执行第N个短语
    if (ctrlOrMeta && !shift && !alt) {
      const numKey = parseInt(e.key)
      if (numKey >= 1 && numKey <= 9) {
        e.preventDefault()
        const handlers = [onQuickOutput1, onQuickOutput2, onQuickOutput3, onQuickOutput4, onQuickOutput5, onQuickOutput6, onQuickOutput7, onQuickOutput8, onQuickOutput9]
        if (handlers[numKey - 1]) handlers[numKey - 1]()
        return
      }
    }

    // Ctrl+C 复制
    if (e.key === 'c' && ctrlOrMeta && !shift && !alt) {
      e.preventDefault()
      if (onCopy) onCopy()
      return
    }

    // Ctrl+E / F2 编辑
    if ((e.key === 'e' && ctrlOrMeta && !shift && !alt) || (e.key === 'F2' && !ctrlOrMeta && !shift && !alt)) {
      e.preventDefault()
      if (onEdit) onEdit()
      return
    }

    // Delete 删除
    if (e.key === 'Delete' && !ctrlOrMeta && !shift && !alt) {
      e.preventDefault()
      if (onDelete) onDelete()
      return
    }

    // Ctrl+N 新建短语
    if (e.key === 'n' && ctrlOrMeta && !shift && !alt) {
      e.preventDefault()
      if (onNewPhrase) onNewPhrase()
      return
    }

    // Ctrl+F 搜索
    if (e.key === 'f' && ctrlOrMeta && !shift && !alt) {
      e.preventDefault()
      if (onSearch) onSearch()
      return
    }

    // Ctrl+P 切换置顶
    if (e.key === 'p' && ctrlOrMeta && !shift && !alt) {
      e.preventDefault()
      if (onTogglePin) onTogglePin()
      return
    }

    // Ctrl+D 克隆短语
    if (e.key === 'd' && ctrlOrMeta && !shift && !alt) {
      e.preventDefault()
      if (onDuplicate) onDuplicate()
      return
    }

    // Ctrl+, 打开设置
    if (e.key === ',' && ctrlOrMeta && !shift && !alt) {
      e.preventDefault()
      if (onSettings) onSettings()
      return
    }

    // Ctrl+Tab / Ctrl+Shift+Tab 切换分类
    if (e.key === 'Tab' && ctrlOrMeta && !alt) {
      e.preventDefault()
      if (shift) {
        if (onPrevCategory) onPrevCategory()
      } else {
        if (onNextCategory) onNextCategory()
      }
      return
    }
  }

  const enable = () => {
    shortcutsEnabled.value = true
  }

  const disable = () => {
    shortcutsEnabled.value = false
  }

  onMounted(() => {
    document.addEventListener('keydown', handleKeyDown, true)
  })

  onUnmounted(() => {
    document.removeEventListener('keydown', handleKeyDown, true)
  })

  return {
    shortcutsEnabled,
    enable,
    disable,
  }
}
