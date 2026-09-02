import { invoke } from '@tauri-apps/api/core'
import { useToast } from '@/components/ui/toast'
import { handleInvokeError } from './errorHandler.js'
import { createContentItem } from './phraseDataConverter.js'
import { t } from '@/i18n'

/**
 * 复制内容到剪贴板
 * @param {Object} options - 复制选项
 * @param {string|Object} options.content - 要复制的内容（可以是字符串或内容项对象）
 * @param {string} options.phraseType - 短语类型 (text, image, file)
 * @param {Function} options.processUserInputs - 处理用户输入变量的函数
 * @returns {Promise<boolean>} - 是否复制成功
 */
export async function copyToClipboard({ content, phraseType, processUserInputs }) {
  const toast = useToast()
  try {
    const contentText = getContentText(content)
    if (phraseType === 'image') {
      const paths = contentText.split(';').map(p => p.trim()).filter(p => p)
      if (paths.length > 0) {
        if (paths.length === 1) {
          await invoke('copy_image_to_clipboard', { image_path: paths[0] })
        } else {
          await invoke('copy_file_to_clipboard', { file_paths: paths })
        }
        toast.success(t('phrase.copiedToClipboard'))
      }
    } else if (phraseType === 'file') {
      const paths = contentText.split(';').map(p => p.trim()).filter(p => p)
      if (paths.length > 0) {
        await invoke('copy_file_to_clipboard', { file_paths: paths })
        toast.success(t('phrase.copiedToClipboard'))
      }
    } else {
      let processedContent = contentText
      const hasUserInputVars = /\{\{(var:|input:)/.test(contentText)
      if (hasUserInputVars && processUserInputs) {
        processedContent = await processUserInputs(contentText)
      }
      if (contentText.includes('{{')) {
        await invoke('copy_processed_text_to_clipboard', { content: processedContent })
      } else {
        await invoke('copy_to_clipboard', { content: processedContent })
      }
      toast.success(t('phrase.copiedToClipboard'))
    }
    return true
  } catch (error) {
    handleInvokeError(error, '复制到剪贴板')
    return false
  }
}

/**
 * 输出短语内容
 * @param {Object} options - 输出选项
 * @param {string|Object} options.content - 要输出的内容（可以是字符串或内容项对象）
 * @param {string} options.phraseType - 短语类型
 * @param {boolean} options.useClipboard - 是否使用剪贴板输出
 * @param {Function} options.processUserInputs - 处理用户输入变量的函数
 * @param {boolean} options.isTextType - 是否为文本类型（需要处理变量）
 * @returns {Promise<boolean>} - 是否输出成功
 */
export async function outputPhraseContent({
  content,
  phraseType,
  useClipboard,
  processUserInputs,
  isTextType = false
}) {
  try {
    const contentText = getContentText(content)
    let processedContent = contentText
    if (isTextType && processUserInputs) {
      processedContent = await processUserInputs(contentText)
    }

    await invoke('output_phrase', {
      content: processedContent,
      phraseType: phraseType || 'text',
      useClipboard
    })
    return true
  } catch (error) {
    handleInvokeError(error, '输出短语', { showMessage: false })
    return false
  }
}

/**
 * 获取内容项的文本内容
 * @param {string|Object} content - 内容项（字符串或对象）
 * @returns {string} - 内容文本
 */
export function getContentText(content) {
  if (typeof content === 'object' && content !== null) {
    return content.text ?? content.value ?? ''
  }
  return content ?? ''
}

/**
 * 获取内容项的执行后事件配置
 * @param {string|Object} content - 内容项（字符串或对象）
 * @returns {Object} - 执行后事件配置
 */
export function getContentAfterExecute(content) {
  if (typeof content === 'object' && content !== null) {
    return {
      afterExecutePhraseId: content.afterExecutePhraseId ?? content.after_execute_phrase_id ?? null,
      afterExecuteDelay: content.afterExecuteDelay ?? content.after_execute_delay ?? 100
    }
  }
  return {
    afterExecutePhraseId: null,
    afterExecuteDelay: 100
  }
}

/**
 * 获取短语的内容数组（标准化为内容项对象）
 * @param {Object} phrase - 短语对象
 * @returns {Array<Object>} - 内容项对象数组
 */
export function getPhraseContentArray(phrase) {
  if (!phrase || !phrase.content) return []
  const contentArray = Array.isArray(phrase.content) ? phrase.content : [phrase.content]
  return contentArray.map(item => createContentItem(item))
}

/**
 * 获取默认内容项
 * @param {Object} phrase - 短语对象
 * @returns {Object} - 默认内容项对象
 */
export function getDefaultContentItem(phrase) {
  const contentArray = getPhraseContentArray(phrase)
  const defaultIndex = phrase?.default_output_index ?? phrase?.defaultOutputIndex ?? 0
  const contentItem = contentArray[defaultIndex] || contentArray[0] || createContentItem('')
  
  if (!contentItem.afterExecutePhraseId) {
    const phraseAfterExecuteId = phrase?.after_execute_phrase_id ?? phrase?.afterExecutePhraseId ?? null
    const phraseAfterExecuteDelay = phrase?.after_execute_delay ?? phrase?.afterExecuteDelay ?? 100
    if (phraseAfterExecuteId) {
      contentItem.afterExecutePhraseId = phraseAfterExecuteId
      contentItem.afterExecuteDelay = phraseAfterExecuteDelay
    }
  }
  
  return contentItem
}

/**
 * 获取默认内容文本
 * @param {Object} phrase - 短语对象
 * @returns {string} - 默认内容文本
 */
export function getDefaultContent(phrase) {
  return getContentText(getDefaultContentItem(phrase))
}

/**
 * 获取指定索引的内容项
 * @param {Object} phrase - 短语对象
 * @param {number} index - 内容索引
 * @returns {Object} - 指定索引的内容项对象
 */
export function getContentItemAtIndex(phrase, index) {
  const contentArray = getPhraseContentArray(phrase)
  return contentArray[index] || createContentItem('')
}

/**
 * 获取指定索引的内容文本
 * @param {Object} phrase - 短语对象
 * @param {number} index - 内容索引
 * @returns {string} - 指定索引的内容文本
 */
export function getContentAtIndex(phrase, index) {
  return getContentText(getContentItemAtIndex(phrase, index))
}

/**
 * 判断是否为文本类型
 * @param {string} phraseType - 短语类型
 * @returns {boolean} - 是否为文本类型
 */
export function isTextType(phraseType) {
  return phraseType === 'text' || !phraseType || phraseType === ''
}

/**
 * 获取短语的所有内容项文本（不包含执行后事件）
 * @param {Object} phrase - 短语对象
 * @returns {string} - 所有内容项文本，用换行符连接
 */
export function getAllContentItemsText(phrase) {
  const contentArray = getPhraseContentArray(phrase)
  return contentArray.map(item => getContentText(item)).join('\n')
}

/**
 * 兼容获取短语的分类ID列表
 * 同时支持 category_ids（数组）和 category_id（单值）两种字段
 * @param {Object} phrase - 短语对象
 * @returns {Array<string>} - 分类ID数组（无分类时为空数组）
 */
export function getPhraseCategoryIds(phrase) {
  if (!phrase) return []
  if (Array.isArray(phrase.category_ids) && phrase.category_ids.length > 0) {
    return phrase.category_ids
  }
  if (phrase.category_id) {
    return [phrase.category_id]
  }
  return []
}

/**
 * 归一化短语的 is_basic_mode（配置表/导入/编辑数据中可能为 null 或 undefined）：
 * - 已是布尔值则原样返回
 * - null/undefined 时根据内容项数量与快捷键推断：
 *   仅一个内容项且无快捷键 → 基础版(true)；否则 → 专业版(false)
 * 推断逻辑与 PhraseEditorCard 的兜底判断保持一致。
 * @param {Object} phrase - 短语对象
 * @returns {boolean} 归一化后的 is_basic_mode 布尔值
 */
export function normalizeIsBasicMode(phrase) {
  if (!phrase) return true
  if (phrase.is_basic_mode === true || phrase.is_basic_mode === false) {
    return phrase.is_basic_mode
  }
  const contentCount = Array.isArray(phrase.content) ? phrase.content.length : 1
  return contentCount === 1 && !phrase.shortcut
}

/**
 * 按分类过滤短语列表
 * 选中"未分类"(uncategorized)时返回没有关联任何分类的短语；
 * 选中具体分类时返回关联该分类的短语；
 * 未指定分类（空字符串）时返回全部
 * @param {Array<Object>} phrases - 短语数组
 * @param {string} selectedCategoryId - 当前选中的分类ID
 * @returns {Array<Object>} - 过滤后的短语数组
 */
export function filterPhrasesByCategory(phrases, selectedCategoryId) {
  if (!selectedCategoryId) return phrases
  if (selectedCategoryId === 'uncategorized') {
    return phrases.filter(p => getPhraseCategoryIds(p).length === 0)
  }
  return phrases.filter(p => getPhraseCategoryIds(p).includes(selectedCategoryId))
}

/**
 * 在短语中搜索关键字（匹配名称或内容文本）
 * @param {Array<Object>} phrases - 短语数组
 * @param {string} query - 搜索关键字
 * @returns {Array<Object>} - 匹配的短语数组
 */
export function filterPhrasesBySearchQuery(phrases, query) {
  if (!query) return phrases
  const q = String(query).toLowerCase()
  return phrases.filter(p => {
    const nameMatch = String(p.name ?? '').toLowerCase().includes(q)
    if (nameMatch) return true
    const contentArray = Array.isArray(p.content) ? p.content : [p.content]
    for (const item of contentArray) {
      const text = getContentText(item)
      if (text && text.toLowerCase().includes(q)) {
        return true
      }
    }
    return false
  })
}
