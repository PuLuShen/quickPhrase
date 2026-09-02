import { ref, computed } from 'vue'
import { invoke } from '@tauri-apps/api/core'
import { useToast } from '@/components/ui/toast'
import { useConfirmDialog } from '@/components/ui/confirm-dialog'
import { normalizeIsBasicMode } from '../utils/phraseActions.js'
import { handleInvokeError } from '../utils/errorHandler.js'
import { t } from '@/i18n'
import logger from '../utils/logger.js'
import { redactId, summarizeContent } from '../utils/logPrivacy.js'

const refreshPhraseShortcuts = async (isTauri) => {
  if (!isTauri) return
  try {
    await invoke('refresh_phrase_shortcuts')
  } catch (error) {
    logger.error('刷新短语快捷键失败:', error)
  }
}

/**
 * 将 content 数组转换为后端期望的 snake_case 格式
 * 前端使用 camelCase（afterExecutePhraseId），后端期望 snake_case（after_execute_phrase_id）
 */
const convertContentToBackendFormat = (content) => {
  if (!Array.isArray(content)) return content
  return content.map(item => {
    if (typeof item === 'string') {
      return item
    }
    if (typeof item === 'object' && item !== null) {
      return {
        text: item.text || '',
        after_execute_phrase_id: item.afterExecutePhraseId || item.after_execute_phrase_id || null,
        after_execute_delay: item.afterExecuteDelay || item.after_execute_delay || 100
      }
    }
    return ''
  })
}

export function usePhrase(phrases, filteredPhrases, settings, isTauri) {
  const toast = useToast()
  const { confirm } = useConfirmDialog()
  const contextMenuPhrase = ref(null)

  const contextMenuPhraseContent = computed(() => {
    if (!contextMenuPhrase.value) return []
    const content = contextMenuPhrase.value.content
    return Array.isArray(content) ? content : [content]
  })

  const deletePhrase = async (phraseId) => {
    if (!isTauri) return
    // 二次确认
    const confirmed = await confirm({
      title: t('phrase.confirmDeleteTitle'),
      message: t('phraseStatus.confirmDelete'),
      type: 'warning'
    })
    if (!confirmed) return
    try {
      const deletedPhrase = phrases.value.find(p => p.id === phraseId)
      const success = await invoke('delete_phrase', { phraseId })
      if (success) {
        phrases.value = phrases.value.filter(p => p.id !== phraseId)
        toast.success(t('phraseStatus.deleted'), {
          duration: 6000,
          actionLabel: t('ux.undo'),
          onAction: async () => {
            if (!deletedPhrase) return
            try {
              if (await invoke('restore_phrase', { phrase: deletedPhrase })) {
                phrases.value.push(deletedPhrase)
                await refreshPhraseShortcuts(isTauri)
              }
            } catch (error) { handleInvokeError(error, '撤销删除短语') }
          }
        })
        await refreshPhraseShortcuts(isTauri)
      } else {
        toast.error(t('phraseStatus.deleteFailed'))
      }
    } catch (error) {
      handleInvokeError(error, '删除短语')
    }
  }

  const handlePhraseConfirm = async (data, mode, editingPhraseData) => {
    try {
      const phraseItems = Array.isArray(data) ? data : [data]
      const batchSummary = phraseItems.reduce((summary, item) => {
        const contentSummary = summarizeContent(item?.content)
        summary.contentCount += contentSummary.itemCount
        summary.textLength += contentSummary.textLength
        summary.types.add(item?.type || 'unknown')
        return summary
      }, { contentCount: 0, textLength: 0, types: new Set() })
      logger.info(
        '[usePhrase] handlePhraseConfirm 开始',
        'operationType:', mode,
        'phraseType:', batchSummary.types.size === 1 ? [...batchSummary.types][0] : 'mixed',
        'phraseCount:', phraseItems.length,
        'contentCount:', batchSummary.contentCount,
        'textLength:', batchSummary.textLength,
        'phraseId:', redactId(editingPhraseData?.id)
      )
      const firstContent = Array.isArray(data.content) && data.content.length > 0 
        ? data.content[0] 
        : { text: '', afterExecutePhraseId: null, afterExecuteDelay: 100 }
      const afterExecutePhraseId = firstContent.afterExecutePhraseId ?? firstContent.after_execute_phrase_id ?? null
      const afterExecuteDelay = firstContent.afterExecuteDelay ?? firstContent.after_execute_delay ?? 100

      if (mode === 'edit' && editingPhraseData.id) {
        const backendContent = convertContentToBackendFormat(data.content)
        const contentSummary = summarizeContent(backendContent)
        logger.info(
          '[usePhrase] 更新短语',
          'phraseType:', data.type || 'unknown',
          'contentCount:', contentSummary.itemCount,
          'textLength:', contentSummary.textLength,
          'phraseId:', redactId(editingPhraseData.id)
        )
        const success = await invoke('update_phrase', {
          phraseId: editingPhraseData.id,
          name: data.name,
          content: backendContent,
          categoryIds: data.categoryIds,
          hidden: data.hidden,
          phraseType: data.type,
          defaultOutputIndex: data.defaultOutputIndex ?? -1,
          afterExecutePhraseId: afterExecutePhraseId ?? '',
          afterExecuteDelay: afterExecuteDelay,
          shortcut: data.shortcut ?? '',
          isBasicMode: data.isBasicMode
        })
        logger.info('[usePhrase] 更新短语结果:', success)
        if (success) {
          const phrase = phrases.value.find(p => p.id === editingPhraseData.id)
          if (phrase) {
            phrase.name = data.name
            phrase.content = data.content
            phrase.category_ids = data.categoryIds || []
            phrase.type = data.type
            phrase.hidden = data.hidden
            phrase.default_output_index = data.defaultOutputIndex
            phrase.shortcut = data.shortcut
            // 归一化 is_basic_mode：编辑器数据可能为 null，保存后统一转为布尔值
            phrase.is_basic_mode = normalizeIsBasicMode({
              is_basic_mode: data.isBasicMode,
              content: data.content,
              shortcut: data.shortcut
            })
            phrase.after_execute_phrase_id = afterExecutePhraseId
            phrase.after_execute_delay = afterExecuteDelay
          }
          toast.success(t('phraseStatus.updated'))
          await refreshPhraseShortcuts(isTauri)
          return true
        } else {
          toast.error(t('phraseStatus.updateFailed'))
          return false
        }
      } else {
        const phrasesToAdd = Array.isArray(data) ? data : [data]
        let successCount = 0
        let failCount = 0

        for (const phraseData of phrasesToAdd) {
          try {
            const pFirstContent = Array.isArray(phraseData.content) && phraseData.content.length > 0 
              ? phraseData.content[0] 
              : { text: '', afterExecutePhraseId: null, afterExecuteDelay: 100 }
            const pAfterExecutePhraseId = pFirstContent.afterExecutePhraseId ?? pFirstContent.after_execute_phrase_id ?? null
            const pAfterExecuteDelay = pFirstContent.afterExecuteDelay ?? pFirstContent.after_execute_delay ?? 100

            const backendContent = convertContentToBackendFormat(phraseData.content)
            const contentSummary = summarizeContent(backendContent)
            logger.info(
              '[usePhrase] 添加短语',
              'phraseType:', phraseData.type || 'unknown',
              'contentCount:', contentSummary.itemCount,
              'textLength:', contentSummary.textLength
            )

            const phrase = await invoke('add_phrase', {
              name: phraseData.name,
              content: backendContent,
              categoryIds: phraseData.categoryIds,
              hidden: phraseData.hidden,
              phraseType: phraseData.type,
              defaultOutputIndex: phraseData.defaultOutputIndex ?? -1,
              afterExecutePhraseId: pAfterExecutePhraseId ?? '',
              afterExecuteDelay: pAfterExecuteDelay,
              shortcut: phraseData.shortcut ?? '',
              isBasicMode: phraseData.isBasicMode
            })
            logger.info(
              '[usePhrase] 添加短语结果',
              'phraseType:', phrase?.type || phraseData.type || 'unknown',
              'phraseId:', redactId(phrase?.id)
            )
            if (phrase) {
              phrases.value.push({ ...phrase, is_basic_mode: normalizeIsBasicMode(phrase) })
              successCount++
            } else {
              logger.warn('[usePhrase] 添加短语返回空结果')
              failCount++
            }
          } catch (phraseError) {
            logger.error('[usePhrase] 添加短语失败:', phraseError)
            failCount++
          }
        }

        if (successCount > 0) {
          if (phrasesToAdd.length > 1) {
            toast.success(t('phraseStatus.addedCount', {
              success: successCount,
              failed: failCount > 0 ? `，${failCount} 个失败` : ''
            }))
          } else {
            toast.success(t('phraseStatus.added'))
          }
          await refreshPhraseShortcuts(isTauri)
          return true
        } else {
          toast.error(t('phraseStatus.addFailed'))
          return false
        }
      }
    } catch (error) {
      handleInvokeError(error, mode === 'edit' ? '更新短语' : '添加短语')
      return false
    }
  }

  const togglePhraseHidden = async () => {
    if (!isTauri) return
    // 在 await 前缓存菜单短语引用：await 期间 hideAllContextMenus 会把
    // contextMenuPhrase 置为 null，await 后再访问会报 null.id 错误
    const menuPhrase = contextMenuPhrase.value
    if (!menuPhrase) return
    try {
      const success = await invoke('update_phrase', {
        phraseId: menuPhrase.id,
        hidden: !menuPhrase.hidden
      })
      if (success) {
        const phrase = phrases.value.find(p => p.id === menuPhrase.id)
        if (phrase) {
          phrase.hidden = !phrase.hidden
          toast.success(phrase.hidden ? t('phraseStatus.hidden') : t('phraseStatus.shown'))
        } else {
          toast.success(t('phraseStatus.shown'))
        }
      } else {
        toast.error(t('phraseStatus.operationFailed'))
      }
    } catch (error) {
      handleInvokeError(error, '切换短语隐藏状态')
    }
  }

  const setContextMenuPhrase = (phrase) => {
    contextMenuPhrase.value = phrase
  }

  const handleBatchEditUpdated = (row) => {
    const phrase = phrases.value.find(p => p.id === row.id)
    if (phrase) {
      phrase.name = row.name.trim()
      phrase.content = row.content
      phrase.category_ids = row.categoryIds || []
      phrase.type = row.type
      phrase.hidden = row.hidden
      phrase.default_output_index = row.defaultOutputIndex
    }
  }

  const handleBatchEditAdded = (phrase) => {
    phrases.value.push(phrase)
  }

  return {
    contextMenuPhrase,
    contextMenuPhraseContent,
    deletePhrase,
    handlePhraseConfirm,
    togglePhraseHidden,
    setContextMenuPhrase,
    handleBatchEditUpdated,
    handleBatchEditAdded,
  }
}
