import { useToast } from '@/components/ui/toast'
import { t } from '@/i18n'
import { summarizeError } from './logPrivacy.js'

/**
 * 错误处理工具函数
 * 提供统一的错误处理和用户友好的错误提示
 */

/**
 * 错误消息映射表
 * 将错误关键字映射到 i18n key，由 t() 解析为当前语言的友好消息
 * key 顺序很重要：先匹配更具体的错误码，再匹配通用关键字
 */
const errorKeyMap = [
  // 网络相关
  { match: 'Network Error', i18nKey: 'errors.networkError' },
  { match: 'Failed to fetch', i18nKey: 'errors.fetchFailed' },
  { match: 'timeout', i18nKey: 'errors.timeout' },
  { match: 'ETIMEDOUT', i18nKey: 'errors.connectionTimeout' },
  { match: 'ECONNREFUSED', i18nKey: 'errors.connectionRefused' },
  // 文件相关
  { match: 'Permission denied', i18nKey: 'errors.permissionDenied' },
  { match: 'File not found', i18nKey: 'errors.fileNotFound' },
  { match: 'File exists', i18nKey: 'errors.fileExists' },
  { match: 'ENOENT', i18nKey: 'errors.entryNotFound' },
  { match: 'EACCES', i18nKey: 'errors.accessDenied' },
  { match: 'EBUSY', i18nKey: 'errors.fileBusy' },
  { match: 'EPERM', i18nKey: 'errors.operationForbidden' },
  // 认证相关
  { match: 'Unauthorized', i18nKey: 'errors.unauthorized' },
  { match: 'Forbidden', i18nKey: 'errors.forbidden' },
  { match: 'Invalid credentials', i18nKey: 'errors.invalidCredentials' },
  { match: 'Token expired', i18nKey: 'errors.tokenExpired' },
  { match: 'Invalid token', i18nKey: 'errors.invalidToken' },
  // 数据相关
  { match: 'Invalid data', i18nKey: 'errors.invalidData' },
  { match: 'Data too large', i18nKey: 'errors.dataTooLarge' },
  { match: 'Duplicate entry', i18nKey: 'errors.duplicateEntry' },
  { match: 'Validation failed', i18nKey: 'errors.validationFailed' },
  { match: 'Parse error', i18nKey: 'errors.parseError' },
  // 系统相关
  { match: 'System error', i18nKey: 'errors.systemError' },
  { match: 'Out of memory', i18nKey: 'errors.outOfMemory' },
  { match: 'Disk full', i18nKey: 'errors.diskFull' },
  { match: 'Unknown error', i18nKey: 'errors.unknownError' },
  // 保存相关
  { match: '保存失败', i18nKey: 'errors.saveFailed' },
  { match: 'Failed to save', i18nKey: 'errors.saveFailed' },
  { match: 'Write error', i18nKey: 'errors.writeError' },
]

/**
 * 获取用户友好的错误消息
 * @param {Error|string} error - 错误对象或错误消息
 * @param {string} defaultMessage - 默认错误消息
 * @returns {string} 用户友好的错误消息
 */
export function getUserFriendlyMessage(error, defaultMessage = null) {
  if (!error) {
    return defaultMessage || t('errors.operationFailed')
  }

  const errorMessage = typeof error === 'string' ? error : error.message || error.toString()

  // 检查错误关键字映射表
  const lowerError = errorMessage.toLowerCase()
  for (const { match, i18nKey } of errorKeyMap) {
    if (lowerError.includes(match.toLowerCase())) {
      return t(i18nKey)
    }
  }

  // 处理 Tauri 特定的错误格式
  if (errorMessage.includes('invoke')) {
    if (errorMessage.includes('rejected') || errorMessage.includes('error')) {
      return t('errors.backendInvokeFailed')
    }
  }

  // 返回原始错误消息（如果看起来是用户友好的）
  if (errorMessage.length < 100 && !errorMessage.includes('Error:') && !errorMessage.includes('Exception')) {
    return errorMessage
  }

  return defaultMessage || t('errors.operationFailed')
}

/**
 * 处理 invoke 调用错误
 * @param {Error} error - 错误对象
 * @param {string} operation - 操作名称（用于日志）
 * @param {Object} options - 配置选项
 * @param {boolean} options.showMessage - 是否显示错误消息（默认：true）
 * @param {string} options.defaultMessage - 默认错误消息
 * @param {Function} options.onError - 错误回调函数
 * @returns {string} 处理后的错误消息
 */
export function handleInvokeError(error, operation = '', options = {}) {
  const {
    showMessage = true,
    defaultMessage = null,
    onError = null
  } = options

  console.error('操作失败:', {
    operationLength: [...String(operation || 'operation')].length,
    error: summarizeError(error),
  })

  const fallback = defaultMessage || (operation ? `${operation} ${t('errors.operationFailed')}` : t('errors.operationFailed'))
  const userMessage = getUserFriendlyMessage(error, fallback)

  if (showMessage) {
    const toast = useToast()
    toast.error(userMessage)
  }

  if (onError && typeof onError === 'function') {
    onError(error, userMessage)
  }

  return userMessage
}

/**
 * 包装异步函数，自动处理错误
 * @param {Function} fn - 异步函数
 * @param {string} operation - 操作名称
 * @param {Object} options - 配置选项
 * @returns {Function} 包装后的函数
 */
export function withErrorHandling(fn, operation = '', options = {}) {
  return async (...args) => {
    try {
      return await fn(...args)
    } catch (error) {
      handleInvokeError(error, operation, options)
      return null
    }
  }
}

/**
 * 安全的 invoke 调用包装器
 * @param {Function} invoke - Tauri 的 invoke 函数
 * @param {string} command - 命令名称
 * @param {Object} args - 参数
 * @param {Object} options - 配置选项
 * @returns {Promise<any>} 调用结果，失败时返回 null
 */
export async function safeInvoke(invoke, command, args = {}, options = {}) {
  const {
    showMessage = true,
    defaultMessage = null,
    onError = null,
    onSuccess = null
  } = options

  try {
    const result = await invoke(command, args)

    if (onSuccess && typeof onSuccess === 'function') {
      onSuccess(result)
    }

    return result
  } catch (error) {
    handleInvokeError(error, command, {
      showMessage,
      defaultMessage,
      onError
    })
    return null
  }
}

/**
 * 批量处理多个异步操作，收集所有错误
 * @param {Array<{fn: Function, name: string}>} operations - 操作列表
 * @param {Object} options - 配置选项
 * @returns {Promise<{results: Array, errors: Array}>}
 */
export async function batchOperations(operations, options = {}) {
  const {
    stopOnError = false,
    showIndividualErrors = false
  } = options

  const results = []
  const errors = []

  for (const { fn, name } of operations) {
    try {
      const result = await fn()
      results.push({ name, result, success: true })
    } catch (error) {
      const errorInfo = { name, error, success: false }
      errors.push(errorInfo)

      if (showIndividualErrors) {
        handleInvokeError(error, name)
      }

      if (stopOnError) {
        break
      }
    }
  }

  // 如果有错误，显示汇总
  if (errors.length > 0 && !showIndividualErrors) {
    const toast = useToast()
    const errorNames = errors.map(e => e.name).join('、')
    toast.warning(t('errors.batchFailedSummary', { names: errorNames, count: errors.length }))
  }

  return { results, errors }
}

/**
 * 创建带重试机制的异步函数
 * @param {Function} fn - 异步函数
 * @param {Object} options - 配置选项
 * @returns {Function} 带重试机制的函数
 */
export function withRetry(fn, options = {}) {
  const {
    maxRetries = 3,
    retryDelay = 1000,
    onRetry = null
  } = options

  return async (...args) => {
    let lastError

    for (let attempt = 0; attempt <= maxRetries; attempt++) {
      try {
        return await fn(...args)
      } catch (error) {
        lastError = error

        if (attempt < maxRetries) {
          if (onRetry && typeof onRetry === 'function') {
            onRetry(error, attempt + 1, maxRetries)
          }

          await new Promise(resolve => setTimeout(resolve, retryDelay * (attempt + 1)))
        }
      }
    }

    throw lastError
  }
}
