import { ref } from 'vue'
import { getCurrentWindow, LogicalSize, currentMonitor } from '@tauri-apps/api/window'

const isTauri = typeof window !== 'undefined' && window.__TAURI_INTERNALS__
const originalSize = ref(null)
const expandedSize = ref(null)
const originalAlwaysOnTop = ref(true)
const toolModeDepth = ref(0)
const legacyExpanded = ref(false)
const isToolMaximized = ref(false)

async function logicalSize(window) {
  const physical = await window.innerSize()
  const scale = await window.scaleFactor()
  return { width: physical.width / scale, height: physical.height / scale }
}

export function useWindowResize() {
  const calculateExpandedSize = async () => {
    const monitor = await currentMonitor()
    const base = originalSize.value
    if (!base) return null
    if (!monitor) return { width: base.width * 2, height: base.height }
    const maxWidth = monitor.size.width / monitor.scaleFactor * 0.9
    const maxHeight = monitor.size.height / monitor.scaleFactor * 0.9
    return { width: Math.min(base.width * 2, maxWidth), height: Math.min(base.height, maxHeight) }
  }

  const enterToolMode = async () => {
    if (!isTauri) return
    const window = getCurrentWindow()
    if (toolModeDepth.value === 0) {
      originalSize.value = await logicalSize(window)
      originalAlwaysOnTop.value = await window.isAlwaysOnTop()
      expandedSize.value = await calculateExpandedSize()
      await window.setAlwaysOnTop(false)
    }
    toolModeDepth.value++
    await window.unminimize()
    await window.maximize()
    isToolMaximized.value = true
  }

  const restoreExpandedWindow = async () => {
    if (!isTauri || !expandedSize.value) return
    const window = getCurrentWindow()
    await window.unminimize()
    await window.unmaximize()
    await window.setSize(new LogicalSize(expandedSize.value.width, expandedSize.value.height))
    await window.center()
    isToolMaximized.value = false
  }

  const maximizeWindow = async () => {
    if (!isTauri) return
    const window = getCurrentWindow()
    await window.unminimize()
    await window.maximize()
    isToolMaximized.value = true
  }

  const minimizeWindow = async () => {
    if (isTauri) await getCurrentWindow().minimize()
  }

  const expandWindow = async (multiplier = 2) => {
    if (!isTauri) return
    const window = getCurrentWindow()
    if (!originalSize.value) originalSize.value = await logicalSize(window)
    const monitor = await currentMonitor()
    const maxWidth = monitor ? monitor.size.width / monitor.scaleFactor * 0.9 : Infinity
    await window.setSize(new LogicalSize(Math.min(originalSize.value.width * multiplier, maxWidth), originalSize.value.height))
    legacyExpanded.value = true
  }

  const exitToolMode = async () => {
    if (!isTauri || toolModeDepth.value === 0) return
    toolModeDepth.value--
    if (toolModeDepth.value > 0) return
    const window = getCurrentWindow()
    await window.unminimize()
    await window.unmaximize()
    if (originalSize.value) await window.setSize(new LogicalSize(originalSize.value.width, originalSize.value.height))
    await window.center()
    await window.setAlwaysOnTop(originalAlwaysOnTop.value)
    isToolMaximized.value = false
    originalSize.value = null
    expandedSize.value = null
  }

  const restoreWindow = async () => {
    if (toolModeDepth.value > 0) return exitToolMode()
    if (!isTauri || !legacyExpanded.value || !originalSize.value) return
    const window = getCurrentWindow()
    await window.unmaximize()
    await window.setSize(new LogicalSize(originalSize.value.width, originalSize.value.height))
    originalSize.value = null
    legacyExpanded.value = false
  }

  return {
    expandWindow,
    restoreWindow,
    enterToolMode,
    exitToolMode,
    restoreExpandedWindow,
    maximizeWindow,
    minimizeWindow,
    isToolMaximized,
  }
}
