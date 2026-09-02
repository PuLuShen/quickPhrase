import { invoke } from '@tauri-apps/api/core'
import { onUnmounted, ref } from 'vue'
import { useToast } from '@/components/ui/toast'
import { handleInvokeError } from '../utils/errorHandler.js'
import logger from '../utils/logger.js'
import { redactId } from '../utils/logPrivacy.js'
import { t } from '../i18n'
import {
  copyToClipboard,
  getDefaultContent,
  getDefaultContentItem,
  getPhraseContentArray,
  getContentText,
  getContentAfterExecute,
  getContentItemAtIndex,
  isTextType
} from '../utils/phraseActions.js'

export function useOutput(settings, isTauri, phrases, showUserInputFn, dynamicVariableNames, requestHide) {
  const toast = useToast()
  // 常规模式输出后隐藏；窗口常驻模式保留窗口，以便连续输出多条短语。
  const hideAfterOutput = () => !settings.value.keep_window_open
  const hideForOutput = async () => {
    if (hideAfterOutput() && requestHide) await requestHide('output')
  }
  const currentChainIds = new Set()
  const executingPhraseIds = ref(new Set())
  const successfulPhraseIds = ref(new Set())
  const beginExecution = (phrase, allowChainExecution = false) => {
    // 文本输出包含剪贴板写入、粘贴与恢复，必须串行执行。快速连点时直接忽略
    // 尚未开始的重复请求，避免大量 invoke 堆积造成界面假死或被误认为退出。
    if (!allowChainExecution && executingPhraseIds.value.size > 0) return false
    if (executingPhraseIds.value.has(phrase.id)) return false
    executingPhraseIds.value = new Set(executingPhraseIds.value).add(phrase.id)
    return true
  }
  const endExecution = (phrase) => {
    const next = new Set(executingPhraseIds.value)
    next.delete(phrase.id)
    executingPhraseIds.value = next
  }
  // 收集所有 setTimeout 句柄，在组件卸载时统一清理，避免回调在卸载后访问已失效状态
  const pendingTimers = new Set()
  const registerTimer = (handle) => {
    pendingTimers.add(handle)
    return handle
  }
  const clearTimer = (handle) => {
    pendingTimers.delete(handle)
  }
  const markSuccess = (phrase) => {
    successfulPhraseIds.value = new Set(successfulPhraseIds.value).add(phrase.id)
    const timer = setTimeout(() => {
      const next = new Set(successfulPhraseIds.value)
      next.delete(phrase.id)
      successfulPhraseIds.value = next
      clearTimer(timer)
    }, 800)
    registerTimer(timer)
  }
  onUnmounted(() => {
    for (const handle of pendingTimers) {
      clearTimeout(handle)
    }
    pendingTimers.clear()
  })

  const escapeRegExp = (string) => {
    return string.replace(/[.*+?^${}()|[\]\\]/g, '\\$&')
  }

  const processUserInputs = async (text) => {
    let result = text
    const variables = {}

    // 不使用全局标志，每次在更新后的 result 上重新匹配
    const varDefPattern = /\{\{var:([^:=}]+)(?:=([^:}]*))?:([^}]+)\}\}/
    let match
    while ((match = varDefPattern.exec(result)) !== null) {
      const varName = match[1]
      const defaultValue = match[2] || ''
      const prompt = match[3]
      if (!variables[varName]) {
        const userInput = await showUserInputFn(prompt, defaultValue)
        variables[varName] = userInput
      }
      // 创建新的正则进行替换（不使用全局标志）
      const varDefFullPattern = new RegExp(`\\{\\{var:${escapeRegExp(varName)}(?:=[^:}]*)?:[^}]+\\}\\}`)
      result = result.replace(varDefFullPattern, variables[varName])
      const varRefPattern = new RegExp(`\\{\\{${escapeRegExp(varName)}\\}\\}`)
      result = result.replace(varRefPattern, variables[varName])
    }

    const simpleVarPattern = /\{\{([a-zA-Z_\u4e00-\u9fa5][a-zA-Z0-9_\u4e00-\u9fa5]*)\}\}/g
    const knownVars = dynamicVariableNames?.value || []
    const processedVars = new Set(Object.keys(variables))

    while ((match = simpleVarPattern.exec(result)) !== null) {
      const varName = match[1]
      if (!knownVars.includes(varName) && !processedVars.has(varName)) {
        const userInput = await showUserInputFn(`请输入 ${varName} 的值：`, '')
        variables[varName] = userInput
        processedVars.add(varName)
        const varRefPattern = new RegExp(`\\{\\{${escapeRegExp(varName)}\\}\\}`, 'g')
        result = result.replace(varRefPattern, userInput)
      }
    }

    const inputPattern = /\{\{input:([^}]+)\}\}/g
    while ((match = inputPattern.exec(result)) !== null) {
      const prompt = match[1]
      const userInput = await showUserInputFn(prompt, '')
      const specificPattern = new RegExp(`\\{\\{input:${escapeRegExp(prompt)}\\}\\}`, 'g')
      result = result.replace(specificPattern, userInput)
    }

    return result
  }

  /**
   * 检测执行后事件的循环引用
   * @param {string} afterExecutePhraseId - 要执行的后续短语ID
   * @returns {boolean} - 是否检测到循环引用
   */
  const checkCircularReference = (afterExecutePhraseId) => {
    if (!afterExecutePhraseId) return false
    
    // 检查目标短语是否已经在当前执行链中
    // 如果是，说明存在真正的循环引用（如 A -> B -> A）
    return currentChainIds.has(afterExecutePhraseId)
  }

  /**
   * 输出单个内容项（支持执行后事件）
   * @param {Object} phrase - 短语对象
   * @param {Object|string} contentItem - 内容项
   * @param {boolean} isChainExecution - 是否是链式执行
   * @param {boolean} hideWindowAfter - 执行后是否隐藏窗口
   * @param {boolean} isPartOfMultiContent - 是否是多内容项执行的一部分
   * @returns {Promise<void>}
   */
  const outputContentItem = async (phrase, contentItem, isChainExecution = false, hideWindowAfter = true, isPartOfMultiContent = false) => {
    if (!isTauri) return

    const contentObj = typeof contentItem === 'object' && contentItem !== null 
      ? contentItem 
      : { text: contentItem, afterExecutePhraseId: null, afterExecuteDelay: 100 }
    
    const contentText = getContentText(contentObj)
    const { afterExecutePhraseId, afterExecuteDelay } = getContentAfterExecute(contentObj)

    // 检测执行后事件的循环引用（只在链式执行时检测）
    if (afterExecutePhraseId && isChainExecution && checkCircularReference(afterExecutePhraseId)) {
      logger.warn(
        t('phrase.afterExecuteCircularReference'),
        'sourceId:', redactId(phrase.id),
        'targetId:', redactId(afterExecutePhraseId)
      )
      toast.warning(t('phrase.circularReferenceWarning'))
      return
    }

    // 记录到当前执行链（用于检测链式执行时的循环引用）
    if (isChainExecution) {
      currentChainIds.add(phrase.id)
    }

    try {
      let processedContent = contentText
      if (isTextType(phrase.type)) {
        processedContent = await processUserInputs(contentText)
      }

      await invoke('output_phrase', {
        content: processedContent,
        phraseType: phrase.type || 'text',
        useClipboard: settings.value.use_clipboard_output
      })

      // 处理内容项级执行后事件
      if (afterExecutePhraseId) {
        const timer = setTimeout(() => {
          try {
            const referencedPhrase = phrases.value.find(p => p.id === afterExecutePhraseId)
            if (referencedPhrase) {
              outputPhrase(referencedPhrase, true, true).catch((e) => {
                logger.error('outputPhrase failed:', e)
                toast.error(t('errors.operationFailed'))
              })
            }
          } finally {
            // 清理当前执行链中的短语ID
            if (isChainExecution) {
              currentChainIds.delete(phrase.id)
            }
            clearTimer(timer)
          }
        }, afterExecuteDelay || 100)
        registerTimer(timer)
        if (hideWindowAfter && !isPartOfMultiContent) await hideForOutput()
        return
      }

      // 没有执行后事件，清理
      if (isChainExecution) {
        currentChainIds.delete(phrase.id)
      }

      if (hideWindowAfter && !isPartOfMultiContent) await hideForOutput()
    } catch (error) {
      handleInvokeError(error, '输出内容项', { defaultMessage: '输出失败' })
      if (isChainExecution) {
        currentChainIds.delete(phrase.id)
      }
      throw error
    }
  }

  /**
   * 输出短语（默认内容项，支持内容项级执行后事件）
   * @param {Object} phrase - 短语对象
   * @param {boolean} isChainExecution - 是否是链式执行
   * @param {boolean} hideWindowAfter - 执行后是否隐藏窗口
   * @returns {Promise<void>}
   */
  const outputPhrase = async (phrase, isChainExecution = false, hideWindowAfter = true) => {
    if (!isTauri) return
    if (!beginExecution(phrase, isChainExecution)) return

    try {
      const defaultContentItem = getDefaultContentItem(phrase)
      await outputContentItem(phrase, defaultContentItem, isChainExecution, hideWindowAfter)
      markSuccess(phrase)
    } catch (error) {
      logger.error('输出短语失败:', error)
    } finally {
      endExecution(phrase)
    }
  }

  /**
   * 输出指定索引的内容项（支持执行后事件）
   * @param {Object} phrase - 短语对象
   * @param {number} index - 内容项索引
   * @param {boolean} hideWindowAfter - 执行后是否隐藏窗口
   * @returns {Promise<void>}
   */
  const outputContentItemByIndex = async (phrase, index, hideWindowAfter = true) => {
    if (!isTauri) return
    if (!beginExecution(phrase)) return

    try {
      const contentItem = getContentItemAtIndex(phrase, index)
      await outputContentItem(phrase, contentItem, false, hideWindowAfter)
      markSuccess(phrase)
    } finally {
      endExecution(phrase)
    }
  }

  /**
   * 输出指定索引的内容项（不执行后事件）
   * @param {Object} phrase - 短语对象
   * @param {number} index - 内容项索引
   * @param {boolean} hideWindowAfter - 执行后是否隐藏窗口
   * @returns {Promise<void>}
   */
  const outputContentItemByIndexWithoutAfterExecute = async (phrase, index, hideWindowAfter = true) => {
    if (!isTauri) return
    if (!beginExecution(phrase)) return

    try {
      const contentItem = getContentItemAtIndex(phrase, index)
      const contentText = getContentText(contentItem)

      let processedContent = contentText
      if (isTextType(phrase.type)) {
        processedContent = await processUserInputs(contentText)
      }

      await invoke('output_phrase', {
        content: processedContent,
        phraseType: phrase.type || 'text',
        useClipboard: settings.value.use_clipboard_output
      })

      if (hideWindowAfter) await hideForOutput()
    } catch (error) {
      handleInvokeError(error, '输出内容项', { defaultMessage: '输出失败' })
    } finally {
      endExecution(phrase)
    }
  }

  /**
   * 逐个输出所有内容项（包含每个内容项的执行后事件）
   * @param {Object} phrase - 短语对象
   * @returns {Promise<void>}
   */
  const outputAllContentItemsWithAfterExecute = async (phrase) => {
    if (!isTauri) return
    if (!beginExecution(phrase)) return

    try {
      const contentArray = getPhraseContentArray(phrase)
      
      for (let i = 0; i < contentArray.length; i++) {
        const isLast = i === contentArray.length - 1
        await outputContentItem(phrase, contentArray[i], false, isLast, true)
        
        if (!isLast) {
          const { afterExecuteDelay } = getContentAfterExecute(contentArray[i])
          await new Promise(resolve => {
            const timer = setTimeout(() => {
              clearTimer(timer)
              resolve()
            }, afterExecuteDelay + 50)
            registerTimer(timer)
          })
        }
      }

      // 检查是否需要隐藏窗口
      await hideForOutput()
    } catch (error) {
      handleInvokeError(error, '输出所有内容项', { defaultMessage: '输出失败' })
    } finally {
      endExecution(phrase)
    }
  }

  const outputAllContentItemsWithoutAfterExecute = async (phrase) => {
    if (!isTauri) return
    if (!beginExecution(phrase)) return

    try {
      const contentArray = getPhraseContentArray(phrase)
      const allTexts = contentArray.map(item => getContentText(item))
      const allContent = allTexts.join('\n')

      let processedContent = allContent
      if (isTextType(phrase.type)) {
        processedContent = await processUserInputs(allContent)
      }

      await invoke('output_phrase', {
        content: processedContent,
        phraseType: phrase.type || 'text',
        useClipboard: settings.value.use_clipboard_output
      })

      await hideForOutput()
    } catch (error) {
      handleInvokeError(error, '输出所有内容项', { defaultMessage: '输出失败' })
    } finally {
      endExecution(phrase)
    }
  }

  const handleCopyPhrase = async (phrase) => {
    if (!isTauri) return

    const content = getDefaultContent(phrase)
    const phraseType = phrase.type || 'text'

    await copyToClipboard({
      content,
      phraseType,
      processUserInputs
    })
  }

  const handleOutputAll = async (phrase) => {
    await outputAllContentItemsWithoutAfterExecute(phrase)
  }

  return {
    executingPhraseIds,
    successfulPhraseIds,
    processUserInputs,
    outputPhrase,
    outputContentItem,
    outputContentItemByIndex,
    outputContentItemByIndexWithoutAfterExecute,
    outputAllContentItemsWithAfterExecute,
    outputAllContentItemsWithoutAfterExecute,
    handleCopyPhrase,
    handleOutputAll,
  }
}
