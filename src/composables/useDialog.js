import { ref, nextTick, watch } from 'vue'

// M24: inputDialogResolve 是 Promise resolve 回调，非响应式数据，不应存储在 ref 中。
// 使用模块级私有变量，避免 ref 包装函数的反模式。
let inputDialogResolve = null

export function useDialog() {
  const showSettingsDialog = ref(false)
  const showAboutDialog = ref(false)
  const showPasswordGeneratorDialog = ref(false)
  const showCategoryDialog = ref(false)
  const showPhraseDialog = ref(false)
  const showBatchAddDialog = ref(false)
  const showBatchEditDialog = ref(false)
  const showBatchCategoryDialog = ref(false)
  const showPhraseSortDialog = ref(false)
  const showInputDialog = ref(false)
  const showTranslateDialog = ref(false)
  const showXmlFormatDialog = ref(false)
  const showJsonFormatDialog = ref(false)
  const showTextCompareDialog = ref(false)
  const showImportExportDialog = ref(false)

  const categoryDialogMode = ref('add')
  const editingCategoryName = ref('')
  const editingCategory = ref(null)
  const phraseDialogMode = ref('add')
  const editingPhraseData = ref({})

  const inputDialogPrompt = ref('')
  const inputDialogDefault = ref('')

  const showUserInput = (prompt, defaultValue = '') => {
    return new Promise((resolve) => {
      // 若存在未完成的旧 Promise，先用默认值 resolve 掉，避免 Promise 永久挂起
      if (inputDialogResolve) {
        const oldResolve = inputDialogResolve
        inputDialogResolve = null
        oldResolve(inputDialogDefault.value)
      }
      inputDialogPrompt.value = prompt
      inputDialogDefault.value = defaultValue
      inputDialogResolve = resolve
      showInputDialog.value = true
    })
  }

  // 监听对话框关闭：若通过非 confirm/cancel 路径关闭（如 ESC、点击遮罩），兜底 resolve Promise
  watch(showInputDialog, (newVal, oldVal) => {
    if (oldVal === true && newVal === false && inputDialogResolve) {
      inputDialogResolve(inputDialogDefault.value)
      inputDialogResolve = null
    }
  })

  const handleInputConfirm = (value) => {
    showInputDialog.value = false
    if (inputDialogResolve) {
      inputDialogResolve(value)
      inputDialogResolve = null
    }
  }

  const handleInputCancel = () => {
    showInputDialog.value = false
    if (inputDialogResolve) {
      inputDialogResolve(inputDialogDefault.value)
      inputDialogResolve = null
    }
  }

  const openCategoryDialog = (mode = 'add', category = null) => {
    categoryDialogMode.value = mode
    editingCategoryName.value = category ? category.name : ''
    editingCategory.value = category
    showCategoryDialog.value = true
  }

  const openPhraseDialog = async (mode = 'add', phrase = null) => {
    phraseDialogMode.value = mode
    
    showPhraseDialog.value = false
    
    await nextTick()
    
    if (phrase) {
      const contentCopy = Array.isArray(phrase.content) 
        ? phrase.content.map(item => ({
            text: item.text ?? item.value ?? '',
            afterExecutePhraseId: item.afterExecutePhraseId ?? item.after_execute_phrase_id ?? null,
            afterExecuteDelay: item.afterExecuteDelay ?? item.after_execute_delay ?? 100
          }))
        : [{ text: phrase.content || '', afterExecutePhraseId: null, afterExecuteDelay: 100 }]
      
      const newData = {
        id: phrase.id,
        name: phrase.name,
        content: contentCopy,
        categoryIds: phrase.category_ids || (phrase.category_id ? [phrase.category_id] : []),
        type: phrase.type || 'text',
        hidden: phrase.hidden || false,
        defaultOutputIndex: phrase.default_output_index ?? null,
        afterExecutePhraseId: phrase.after_execute_phrase_id ?? null,
        afterExecuteDelay: phrase.after_execute_delay ?? 100,
        shortcut: phrase.shortcut ?? null,
        isBasicMode: phrase.is_basic_mode ?? null
      }
      editingPhraseData.value = newData
    } else {
      editingPhraseData.value = {}
    }
    
    await nextTick()
    showPhraseDialog.value = true
  }

  const handlePasswordGeneratorAddPhrase = (phrase, phrases) => {
    phrases.value.push(phrase)
  }

  return {
    showSettingsDialog,
    showAboutDialog,
    showPasswordGeneratorDialog,
    showTranslateDialog,
    showXmlFormatDialog,
    showJsonFormatDialog,
    showTextCompareDialog,
    showImportExportDialog,
    showCategoryDialog,
    showPhraseDialog,
    showBatchAddDialog,
    showBatchEditDialog,
    showBatchCategoryDialog,
    showPhraseSortDialog,
    showInputDialog,
    categoryDialogMode,
    editingCategoryName,
    editingCategory,
    phraseDialogMode,
    editingPhraseData,
    inputDialogPrompt,
    inputDialogDefault,
    showUserInput,
    handleInputConfirm,
    handleInputCancel,
    openCategoryDialog,
    openPhraseDialog,
    handlePasswordGeneratorAddPhrase,
  }
}
