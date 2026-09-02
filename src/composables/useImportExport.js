import { invoke } from '@tauri-apps/api/core'
import { useToast } from '@/components/ui/toast'
import { normalizeIsBasicMode } from '../utils/phraseActions.js'
import { redactId, summarizeError } from '../utils/logPrivacy.js'
import { t } from '../i18n'

/**
 * 导入导出逻辑 composable
 * 解决问题45：从 App.vue 提取导入逻辑
 * 解决问题52：成功/失败计数与统计反馈（不实现真正的回滚，因为 Tauri 后端不支持事务）
 * @param {import('vue').Ref<Array>} categories - 分类响应式引用
 * @param {import('vue').Ref<Array>} phrases - 短语响应式引用
 * @param {boolean} isTauri - 是否运行在 Tauri 环境
 */
export function useImportExport(categories, phrases, isTauri) {
  const toast = useToast()

  /**
   * 处理导入数据
   * @param {Object} param0 - 导入数据
   * @param {Array} param0.categories - 要导入的分类数组
   * @param {Array} param0.phrases - 要导入的短语数组
   */
  const handleImportData = async ({ categories: importedCategories = [], phrases: importedPhrases = [] }) => {
    if (!isTauri) return

    let successCategoryCount = 0
    let failedCategoryCount = 0
    let successPhraseCount = 0
    let failedPhraseCount = 0

    // 导入分类
    for (const category of importedCategories) {
      try {
        const newCategory = await invoke('add_category', { name: category.name })
        if (newCategory) {
          categories.value.push(newCategory)
          successCategoryCount++
        } else {
          failedCategoryCount++
        }
      } catch (error) {
        failedCategoryCount++
        console.error('导入分类失败:', {
          nameLength: [...String(category.name ?? '')].length,
          error: summarizeError(error),
        })
      }
    }

    // 导入短语
    for (const phrase of importedPhrases) {
      try {
        const newPhrase = await invoke('add_phrase', {
          name: phrase.name,
          content: phrase.content,
          categoryIds: phrase.category_ids,
          hidden: phrase.hidden,
          phraseType: phrase.type,
          defaultOutputIndex: phrase.default_output_index,
          afterExecutePhraseId: phrase.after_execute_phrase_id,
          afterExecuteDelay: phrase.after_execute_delay,
          shortcut: phrase.shortcut,
          isBasicMode: phrase.is_basic_mode
        })
        if (newPhrase) {
          phrases.value.push({ ...newPhrase, is_basic_mode: normalizeIsBasicMode(newPhrase) })
          successPhraseCount++
        } else {
          failedPhraseCount++
        }
      } catch (error) {
        failedPhraseCount++
        console.error('导入短语失败:', {
          phraseId: redactId(phrase.id),
          nameLength: [...String(phrase.name ?? '')].length,
          error: summarizeError(error),
        })
      }
    }

    // 问题52：完成后向用户显示统计信息
    const totalSuccess = successCategoryCount + successPhraseCount
    const totalFailed = failedCategoryCount + failedPhraseCount

    if (totalFailed === 0) {
      toast.success(t('importExport.importSuccess', {
        categories: successCategoryCount,
        phrases: successPhraseCount
      }))
    } else if (totalSuccess === 0) {
      toast.error(t('importExport.importAllFailed', {
        categories: failedCategoryCount,
        phrases: failedPhraseCount
      }))
    } else {
      toast.warning(t('importExport.importPartialSuccess', {
        successCategories: successCategoryCount,
        failedCategories: failedCategoryCount,
        successPhrases: successPhraseCount,
        failedPhrases: failedPhraseCount
      }))
    }
  }

  return {
    handleImportData,
  }
}
