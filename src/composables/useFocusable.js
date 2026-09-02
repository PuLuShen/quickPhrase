import { ref } from 'vue'
import { invoke } from '@tauri-apps/api/core'
import { listen } from '@tauri-apps/api/event'
import logger from '../utils/logger.js'
import isTauri from '../utils/env.js'

// 单例状态：与后端窗口的 set_focusable 状态保持同步
const isFocusable = ref(false)

// 标记事件监听器是否已注册，避免重复注册
let unlistenFocusableChanged = null

/**
 * 注册后端 focusable-changed 事件监听器
 * 后端在 show_window_at_cursor 等场景修改 focusable 状态时会 emit 该事件
 * 前端通过此事件同步 isFocusable 状态，避免与后端不一致
 */
const ensureFocusableChangedListener = async () => {
  if (!isTauri || unlistenFocusableChanged) return
  try {
    unlistenFocusableChanged = await listen('focusable-changed', (event) => {
      const newFocusable = !!event.payload
      if (isFocusable.value !== newFocusable) {
        isFocusable.value = newFocusable
        logger.debug('[useFocusable] 后端同步状态:', newFocusable)
      }
    })
  } catch (error) {
    logger.error('[useFocusable] 注册 focusable-changed 监听失败:', error)
  }
}

// 模块加载时立即尝试注册监听器（异步执行，不阻塞模块加载）
if (isTauri) {
  ensureFocusableChangedListener()
}

export function useFocusable() {
  const setFocusable = async (focusable) => {
    if (isFocusable.value === focusable) return

    try {
      await invoke('set_focusable', { focusable })
      isFocusable.value = focusable
    } catch (error) {
      logger.error('[useFocusable] 设置窗口焦点状态失败:', error)
    }
  }

  const enableFocus = () => setFocusable(true)
  const disableFocus = () => setFocusable(false)

  // 同步重置前端状态（不调用 IPC）
  // 用于窗口隐藏等场景：后端会在 show_window_at_cursor 中调用 set_focusable(false)
  // 这里立即重置前端状态，避免 isFocusable 残留为 true 导致下次 enableFocus 提前返回
  // 修复 bug：窗口隐藏后 isFocusable 残留 true，再次唤出后输入框无法获得焦点
  const resetFocusableState = () => {
    if (isFocusable.value !== false) {
      isFocusable.value = false
    }
  }

  return {
    isFocusable,
    setFocusable,
    enableFocus,
    disableFocus,
    resetFocusableState,
  }
}
