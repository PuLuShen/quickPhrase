/**
 * DOM 工具函数
 * 抽取各处重复的 DOM 判断逻辑，统一维护
 */

/**
 * 判断元素是否为可输入元素
 * 用于焦点管理和键盘快捷键处理：在输入元素中时不响应全局快捷键
 *
 * 判断范围：
 * - 原生 input/textarea/select
 * - contentEditable 元素
 * - Radix UI 复合组件（combobox/textbox/popper content）
 *
 * @param {Element|null} element - 待判断的 DOM 元素
 * @returns {boolean} 是否为输入元素
 */
export function isInputElement(element) {
  if (!element) return false
  const tagName = element.tagName?.toLowerCase()
  if (tagName === 'input' || tagName === 'textarea' || tagName === 'select') {
    return true
  }
  if (element.isContentEditable) {
    return true
  }
  const uiInput = element.closest(
    'input, textarea, select, [role="combobox"], [role="textbox"], [data-radix-popper-content-wrapper]'
  )
  if (uiInput) {
    return true
  }
  return false
}
