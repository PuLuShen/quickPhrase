/**
 * 对日志中的内部 ID 做最小化展示，只保留末四位和总长度。
 */
export function redactId(value) {
  if (value === null || value === undefined || value === '') return '<empty>'
  const id = String(value)
  const length = [...id].length
  const suffix = length > 4 ? [...id].slice(-4).join('') : ''
  return `***${suffix}(len=${length})`
}

/**
 * 汇总短语内容，只返回结构类型、条目数和正文字符数。
 */
export function summarizeContent(content) {
  const items = Array.isArray(content) ? content : [content]
  const length = items.reduce((total, item) => {
    if (typeof item === 'string') return total + [...item].length
    if (item && typeof item === 'object' && typeof item.text === 'string') {
      return total + [...item.text].length
    }
    return total
  }, 0)

  return {
    structureType: Array.isArray(content) ? 'array' : typeof content,
    itemCount: items.length,
    textLength: length,
  }
}

/**
 * 将异常压缩为可排障但不包含原始消息的元数据。
 */
export function summarizeError(error) {
  const message = error instanceof Error ? error.message : String(error ?? '')
  return {
    type: error instanceof Error ? 'error' : typeof error,
    messageLength: [...message].length,
  }
}
