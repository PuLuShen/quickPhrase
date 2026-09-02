/**
 * 短语数据格式转换工具
 * 统一处理不同格式的短语数据
 */

/**
 * 创建内容项对象
 * @param {string|Object} content - 内容值或内容项对象
 * @returns {Object} 内容项对象
 */
export function createContentItem(content = '') {
  if (typeof content === 'object' && content !== null) {
    return {
      text: content.text ?? content.value ?? '',
      afterExecutePhraseId: content.afterExecutePhraseId ?? content.after_execute_phrase_id ?? null,
      afterExecuteDelay: content.afterExecuteDelay ?? content.after_execute_delay ?? 100
    }
  }
  return {
    text: content ?? '',
    afterExecutePhraseId: null,
    afterExecuteDelay: 100
  }
}

/**
 * 标准化短语数据格式
 * @param {Object} data - 原始短语数据
 * @param {Object} options - 配置选项
 * @param {string} options.defaultCategoryId - 默认分类ID（用于新建短语）
 * @param {boolean} options.includeId - 是否包含ID字段
 * @returns {Object} 标准化后的短语数据
 */
export function normalizePhraseData(data, options = {}) {
  // 防止 data 为 null 或 undefined
  const safeData = data || {}
  const { defaultCategoryId = null, includeId = false } = options

  // 处理 content 字段：支持旧格式（字符串数组）和新格式（对象数组）
  let contentValue = [createContentItem('')]
  if (safeData.content) {
    if (Array.isArray(safeData.content)) {
      if (safeData.content.length > 0) {
        contentValue = safeData.content.map(item => createContentItem(item))
      } else {
        contentValue = [createContentItem('')]
      }
    } else {
      contentValue = [createContentItem(safeData.content)]
    }
  }

  // 处理 categoryIds 字段：支持多种格式
  // 支持的字段名：categoryIds, categoryId, category_ids, category_id
  let categoryIdsValue = []
  if (safeData.categoryIds && Array.isArray(safeData.categoryIds)) {
    categoryIdsValue = safeData.categoryIds
  } else if (safeData.category_id && Array.isArray(safeData.category_id)) {
    categoryIdsValue = safeData.category_id
  } else if (safeData.categoryIds) {
    categoryIdsValue = [safeData.categoryIds]
  } else if (safeData.categoryId) {
    categoryIdsValue = [safeData.categoryId]
  } else if (safeData.category_id) {
    categoryIdsValue = [safeData.category_id]
  } else if (defaultCategoryId) {
    categoryIdsValue = [defaultCategoryId]
  }

  // 构建标准化数据对象
  const normalizedData = {
    name: safeData.name || '',
    content: contentValue,
    categoryIds: categoryIdsValue,
    type: safeData.type || 'text',
    hidden: safeData.hidden || false,
    defaultOutputIndex: safeData.defaultOutputIndex ?? safeData.default_output_index ?? null,
    shortcut: safeData.shortcut ?? null,
    isBasicMode: safeData.isBasicMode ?? safeData.is_basic_mode ?? null
  }

  // 如果需要包含ID，则添加ID字段
  if (includeId && safeData.id) {
    normalizedData.id = safeData.id
  }

  return normalizedData
}

/**
 * 创建空的短语数据对象
 * @param {string} defaultCategoryId - 默认分类ID
 * @returns {Object} 空的短语数据对象
 */
export function createEmptyPhraseData(defaultCategoryId = null) {
  return {
    name: '',
    content: [createContentItem('')],
    categoryIds: defaultCategoryId ? [defaultCategoryId] : [],
    type: 'text',
    hidden: false,
    defaultOutputIndex: null,
    shortcut: null,
    isBasicMode: true
  }
}
