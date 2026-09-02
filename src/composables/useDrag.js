import { ref, onUnmounted } from 'vue'

export function useDrag() {
  const leftPanelWidth = ref(135)
  const isCategoryCollapsed = ref(false)
  const isDragging = ref(false)
  const dragStartX = ref(0)
  const dragStartWidth = ref(0)

  const onDrag = (e) => {
    if (!isDragging.value) return
    const deltaX = e.clientX - dragStartX.value
    let newWidth = dragStartWidth.value + deltaX
    newWidth = Math.max(100, Math.min(300, newWidth))
    leftPanelWidth.value = newWidth
  }

  const stopDrag = () => {
    isDragging.value = false
    document.removeEventListener('mousemove', onDrag)
    document.removeEventListener('mouseup', stopDrag)
  }

  const startDrag = (e) => {
    isDragging.value = true
    dragStartX.value = e.clientX
    dragStartWidth.value = leftPanelWidth.value
    document.addEventListener('mousemove', onDrag)
    document.addEventListener('mouseup', stopDrag)
  }

  const handleCategoryCollapse = (collapsed) => {
    isCategoryCollapsed.value = collapsed
  }

  // 兜底清理：防止窗口失焦等异常情况下监听器未移除
  onUnmounted(() => {
    document.removeEventListener('mousemove', onDrag)
    document.removeEventListener('mouseup', stopDrag)
  })

  return {
    leftPanelWidth,
    isCategoryCollapsed,
    isDragging,
    startDrag,
    stopDrag,
    handleCategoryCollapse,
  }
}
