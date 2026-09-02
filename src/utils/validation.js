/**
 * 短语数据验证工具
 *
 * TODO(i18n): 当前验证错误消息为硬编码中文。后续应改为返回 i18n key 或 error code，
 * 由调用方通过 t() 翻译为当前语言的友好消息。改造时需同步更新所有调用点。
 */

/**
 * 验证短语名称
 * @param {string} name - 短语名称
 * @returns {object} 验证结果 { valid: boolean, message: string }
 */
export function validatePhraseName(name) {
  if (!name || typeof name !== 'string') {
    return {
      valid: false,
      message: '短语名称不能为空'
    }
  }

  const trimmedName = name.trim()
  if (trimmedName.length === 0) {
    return {
      valid: false,
      message: '短语名称不能为空'
    }
  }

  if (trimmedName.length > 100) {
    return {
      valid: false,
      message: '短语名称长度不能超过100个字符'
    }
  }

  return { valid: true, message: '' }
}

/**
 * 获取内容项的文本
 * @param {string|object} item - 内容项
 * @returns {string} 文本内容
 */
function getContentText(item) {
  if (typeof item === 'string') {
    return item
  }
  if (typeof item === 'object' && item !== null) {
    return item.text || ''
  }
  return ''
}

/**
 * 验证短语内容
 * @param {string|Array} content - 短语内容
 * @param {string} type - 短语类型
 * @returns {object} 验证结果 { valid: boolean, message: string }
 */
export function validatePhraseContent(content, type = 'text') {
  // 非文本类型的内容可以为空（如图片、文件等可能通过其他方式设置）
  if (type !== 'text') {
    // 对于非文本类型，检查是否有内容
    if (!content) {
      return {
        valid: false,
        message: `${getTypeLabel(type)}内容不能为空`
      }
    }

    if (Array.isArray(content)) {
      const hasValidContent = content.some(item => getContentText(item)?.trim())
      if (!hasValidContent) {
        return {
          valid: false,
          message: `${getTypeLabel(type)}内容不能为空`
        }
      }
    } else if (typeof content === 'string') {
      if (!content.trim()) {
        return {
          valid: false,
          message: `${getTypeLabel(type)}内容不能为空`
        }
      }
    }

    return { valid: true, message: '' }
  }

  // 文本类型必须有内容
  if (!content) {
    return {
      valid: false,
      message: '文本内容不能为空'
    }
  }

  if (Array.isArray(content)) {
    const hasValidContent = content.some(item => getContentText(item)?.trim())
    if (!hasValidContent) {
      return {
        valid: false,
        message: '文本内容不能为空'
      }
    }
  } else if (typeof content === 'string') {
    if (!content.trim()) {
      return {
        valid: false,
        message: '文本内容不能为空'
      }
    }
  } else {
    return {
      valid: false,
      message: '内容格式不正确'
    }
  }

  return { valid: true, message: '' }
}

/**
 * 验证完整的短语数据
 * @param {object} phrase - 短语数据对象
 * @returns {object} 验证结果 { valid: boolean, errors: string[] }
 */
export function validatePhrase(phrase) {
  const errors = []

  if (!phrase || typeof phrase !== 'object') {
    return {
      valid: false,
      errors: ['短语数据无效']
    }
  }

  // 验证名称
  const nameResult = validatePhraseName(phrase.name)
  if (!nameResult.valid) {
    errors.push(nameResult.message)
  }

  // 验证内容
  const contentResult = validatePhraseContent(phrase.content, phrase.type)
  if (!contentResult.valid) {
    errors.push(contentResult.message)
  }

  // 验证默认输出索引
  if (phrase.defaultOutputIndex !== null && phrase.defaultOutputIndex !== undefined) {
    const contentArray = Array.isArray(phrase.content) ? phrase.content : [phrase.content]
    if (phrase.defaultOutputIndex < 0 || phrase.defaultOutputIndex >= contentArray.length) {
      errors.push('默认输出索引超出范围')
    }
  }

  // 验证延迟时间
  if (phrase.afterExecuteDelay !== null && phrase.afterExecuteDelay !== undefined) {
    if (typeof phrase.afterExecuteDelay !== 'number' || phrase.afterExecuteDelay < 0) {
      errors.push('延迟时间必须为非负数')
    }
  }

  return {
    valid: errors.length === 0,
    errors
  }
}

/**
 * 验证短语编辑器列表
 * @param {Array} editors - 短语编辑器数组
 * @returns {object} 验证结果 { valid: boolean, errors: string[], validEditors: Array }
 */
export function validatePhraseEditors(editors) {
  if (!Array.isArray(editors) || editors.length === 0) {
    return {
      valid: false,
      errors: ['至少需要一个短语编辑器'],
      validEditors: []
    }
  }

  const errors = []
  const validEditors = []

  editors.forEach((editor, index) => {
    const result = validatePhrase(editor)
    if (result.valid) {
      validEditors.push(editor)
    } else {
      // 为错误信息添加索引，方便定位
      const indexedErrors = result.errors.map(err => {
        if (editors.length === 1) {
          return err
        }
        return `短语 ${index + 1}: ${err}`
      })
      errors.push(...indexedErrors)
    }
  })

  return {
    valid: errors.length === 0,
    errors,
    validEditors
  }
}

/**
 * 获取类型标签
 * @param {string} type - 短语类型
 * @returns {string} 类型标签
 */
function getTypeLabel(type) {
  const labels = {
    text: '文本',
    image: '图片',
    file: '文件',
    key: '按键',
    webpage: '网页'
  }
  return labels[type] || '文本'
}

/**
 * 过滤有效的短语（用于批量编辑）
 * @param {Array} phrases - 短语数组
 * @returns {Array} 有效的短语数组
 */
export function filterValidPhrases(phrases) {
  if (!Array.isArray(phrases)) {
    return []
  }

  return phrases.filter(phrase => {
    const result = validatePhrase(phrase)
    return result.valid
  })
}

/**
 * 获取验证错误摘要
 * @param {Array} errors - 错误数组
 * @returns {string} 错误摘要
 */
export function getErrorSummary(errors) {
  if (!errors || errors.length === 0) {
    return ''
  }

  if (errors.length === 1) {
    return errors[0]
  }

  if (errors.length <= 3) {
    return errors.join('；')
  }

  return `${errors.slice(0, 3).join('；')}；还有 ${errors.length - 3} 个错误`
}
