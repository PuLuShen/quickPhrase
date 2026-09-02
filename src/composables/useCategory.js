import { ref, computed } from 'vue'
import { invoke } from '@tauri-apps/api/core'
import { useToast } from '@/components/ui/toast'
import { handleInvokeError } from '../utils/errorHandler.js'
import { t } from '@/i18n'

export function useCategory(categories, phrases, selectedCategoryId, isTauri) {
  const toast = useToast()
  // 响应式数据
  const contextMenuCategory = ref(null)

  // 计算属性
  const canMoveCategoryUp = computed(() => {
    if (!contextMenuCategory.value) return false
    const index = categories.value.findIndex(c => c.id === contextMenuCategory.value.id)
    return index > 0
  })

  const canMoveCategoryDown = computed(() => {
    if (!contextMenuCategory.value) return false
    const index = categories.value.findIndex(c => c.id === contextMenuCategory.value.id)
    return index < categories.value.length - 1
  })

  const deleteCategory = async (categoryId) => {
    if (!isTauri) return
    try {
      const deletedCategory = categories.value.find(c => c.id === categoryId)
      const phraseIds = phrases.value.filter(p =>
        p.category_id === categoryId || (p.category_ids || []).includes(categoryId)
      ).map(p => p.id)
      const success = await invoke('delete_category', { categoryId })
      if (success) {
        categories.value = categories.value.filter(c => c.id !== categoryId)
        if (selectedCategoryId.value === categoryId) {
          selectedCategoryId.value = categories.value.length > 0 ? categories.value[0].id : ''
        }
        for (const phrase of phrases.value) {
          phrase.category_ids = (phrase.category_ids || []).filter(id => id !== categoryId)
          phrase.category_id = phrase.category_ids[0] || ''
        }
        toast.success(t('category.deleted'), {
          duration: 6000,
          actionLabel: t('ux.undo'),
          onAction: async () => {
            if (!deletedCategory) return
            try {
              if (await invoke('restore_category', { category: deletedCategory, phraseIds })) {
                categories.value.push(deletedCategory)
                for (const phrase of phrases.value.filter(p => phraseIds.includes(p.id))) {
                  phrase.category_ids = [...(phrase.category_ids || []), categoryId]
                  phrase.category_id ||= categoryId
                }
              }
            } catch (error) { handleInvokeError(error, '撤销删除分类') }
          }
        })
      } else {
        toast.error(t('category.deleteFailed'))
      }
    } catch (error) {
      handleInvokeError(error, '删除分类')
    }
  }

  const handleCategoryConfirm = async (name, mode, editingCategory) => {
    try {
      const category = editingCategory?.value !== undefined ? editingCategory.value : editingCategory
      if (mode === 'edit' && category) {
        const success = await invoke('update_category', {
          categoryId: category.id,
          name: name
        })
        if (success) {
          const cat = categories.value.find(c => c.id === category.id)
          if (cat) {
            cat.name = name
          }
          toast.success(t('category.updated'))
        } else {
          toast.error(t('category.updateFailed'))
        }
      } else {
        const newCategory = await invoke('add_category', { name })
        if (newCategory) {
          categories.value.push(newCategory)
          toast.success(t('category.added'))
        } else {
          toast.error(t('category.addFailed'))
        }
      }
    } catch (error) {
      handleInvokeError(error, mode === 'edit' ? '更新分类' : '添加分类')
    }
  }

  const moveCategoryUp = async () => {
    if (!contextMenuCategory.value) return
    const index = categories.value.findIndex(c => c.id === contextMenuCategory.value.id)
    if (index > 0) {
      const categoryList = [...categories.value]
      const [removed] = categoryList.splice(index, 1)
      categoryList.splice(index - 1, 0, removed)
      categories.value = categoryList
      if (isTauri) {
        try {
          await invoke('reorder_categories', {
            categoryIds: categoryList.map(c => c.id)
          })
        } catch (error) {
          handleInvokeError(error, '移动分类')
        }
      }
    }
  }

  const moveCategoryDown = async () => {
    if (!contextMenuCategory.value) return
    const index = categories.value.findIndex(c => c.id === contextMenuCategory.value.id)
    if (index < categories.value.length - 1) {
      const categoryList = [...categories.value]
      const [removed] = categoryList.splice(index, 1)
      categoryList.splice(index + 1, 0, removed)
      categories.value = categoryList
      if (isTauri) {
        try {
          await invoke('reorder_categories', {
            categoryIds: categoryList.map(c => c.id)
          })
        } catch (error) {
          handleInvokeError(error, '移动分类')
        }
      }
    }
  }

  const setContextMenuCategory = (category) => {
    contextMenuCategory.value = category
  }

  return {
    contextMenuCategory,
    canMoveCategoryUp,
    canMoveCategoryDown,
    deleteCategory,
    handleCategoryConfirm,
    moveCategoryUp,
    moveCategoryDown,
    setContextMenuCategory,
  }
}
