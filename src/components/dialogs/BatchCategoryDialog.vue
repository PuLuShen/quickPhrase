<template>
  <FullscreenDialog
    :model-value="modelValue"
    :title="t('batchCategory.title')"
    :header-title="t('batchCategory.title')"
    :header-subtitle="t('batchCategory.subtitle')"
    :confirm-text="t('batchCategory.apply')"
    :confirm-loading="saving"
    :footer-hint="t('batchCategory.selectedCount', { count: selectedIds.size })"
    @update:model-value="emit('update:modelValue', $event)"
    @confirm="applyChanges"
    @cancel="emit('update:modelValue', false)"
  >
    <div class="batch-category-page">
      <div class="batch-toolbar">
        <Input v-model="query" :placeholder="t('batchCategory.searchPlaceholder')" class="search-input" />
        <Button variant="outline" @click="toggleAllVisible">{{ allVisibleSelected ? t('batchCategory.clearVisible') : t('batchCategory.selectVisible') }}</Button>
        <div class="operation-switch">
          <button v-for="item in operations" :key="item.value" :class="{ active: operation === item.value }" @click="operation = item.value">{{ item.label }}</button>
        </div>
        <Select v-model="categoryId">
          <SelectTrigger class="category-select"><SelectValue /></SelectTrigger>
          <SelectContent>
            <SelectItem value="favorite">⭐ {{ t('category.favorite') }}</SelectItem>
            <SelectItem v-for="category in categories" :key="category.id" :value="category.id">{{ category.name }}</SelectItem>
          </SelectContent>
        </Select>
      </div>
      <div class="batch-tip">{{ operationTip }}</div>
      <div class="phrase-selection-list">
        <label v-for="phrase in filteredPhrases" :key="phrase.id" class="phrase-selection-item">
          <Checkbox :checked="selectedIds.has(phrase.id)" @update:checked="setSelected(phrase.id, $event)" />
          <span class="phrase-selection-name">{{ phrase.name }}</span>
          <span v-if="isFavorite(phrase)" class="favorite-mark">★</span>
          <span class="phrase-categories">{{ categoryNames(phrase) }}</span>
        </label>
        <div v-if="!filteredPhrases.length" class="empty-result">{{ t('batchCategory.noResults') }}</div>
      </div>
    </div>
  </FullscreenDialog>
</template>

<script setup>
import { computed, ref, watch } from 'vue'
import { invoke } from '@tauri-apps/api/core'
import FullscreenDialog from '@/components/common/FullscreenDialog.vue'
import { Button } from '@/components/ui/button'
import { Checkbox } from '@/components/ui/checkbox'
import { Input } from '@/components/ui/input'
import { Select, SelectContent, SelectItem, SelectTrigger, SelectValue } from '@/components/ui/select'
import { useI18n } from '@/i18n'
import { useToast } from '@/components/ui/toast'
import { handleInvokeError } from '@/utils/errorHandler'

const props = defineProps({
  modelValue: { type: Boolean, default: false },
  phrases: { type: Array, default: () => [] },
  categories: { type: Array, default: () => [] },
})
const emit = defineEmits(['update:modelValue', 'applied'])
const { t } = useI18n()
const toast = useToast()
const query = ref('')
const selectedIds = ref(new Set())
const operation = ref('add')
const categoryId = ref('favorite')
const saving = ref(false)

const operations = computed(() => [
  { value: 'add', label: t('batchCategory.add') },
  { value: 'remove', label: t('batchCategory.remove') },
  { value: 'replace', label: t('batchCategory.replace') },
])
const operationTip = computed(() => t(`batchCategory.${operation.value}Tip`))
const filteredPhrases = computed(() => {
  const value = query.value.trim().toLocaleLowerCase()
  if (!value) return props.phrases
  return props.phrases.filter(phrase => String(phrase.name || '').toLocaleLowerCase().includes(value))
})
const allVisibleSelected = computed(() => filteredPhrases.value.length > 0 && filteredPhrases.value.every(item => selectedIds.value.has(item.id)))
const phraseCategoryIds = phrase => [...new Set(phrase.category_ids || (phrase.category_id ? [phrase.category_id] : []))]
const isFavorite = phrase => phraseCategoryIds(phrase).includes('favorite')
const categoryNames = phrase => phraseCategoryIds(phrase).map(id => id === 'favorite' ? t('category.favorite') : props.categories.find(item => item.id === id)?.name).filter(Boolean).join('、') || t('category.uncategorized')

const setSelected = (id, selected) => {
  const next = new Set(selectedIds.value)
  if (selected) next.add(id)
  else next.delete(id)
  selectedIds.value = next
}
const toggleAllVisible = () => {
  const next = new Set(selectedIds.value)
  for (const phrase of filteredPhrases.value) {
    if (allVisibleSelected.value) next.delete(phrase.id)
    else next.add(phrase.id)
  }
  selectedIds.value = next
}
const applyChanges = async () => {
  if (!selectedIds.value.size) {
    toast.warning(t('batchCategory.selectAtLeastOne'))
    return
  }
  saving.value = true
  const changes = []
  try {
    for (const phrase of props.phrases.filter(item => selectedIds.value.has(item.id))) {
      let ids = phraseCategoryIds(phrase)
      if (operation.value === 'add' && !ids.includes(categoryId.value)) ids.push(categoryId.value)
      else if (operation.value === 'remove') ids = ids.filter(id => id !== categoryId.value)
      else if (operation.value === 'replace') ids = [categoryId.value]
      await invoke('update_phrase', { phraseId: phrase.id, categoryIds: ids })
      changes.push({ id: phrase.id, categoryIds: ids })
    }
    emit('applied', changes)
    emit('update:modelValue', false)
    toast.success(t('batchCategory.success', { count: changes.length }))
  } catch (error) {
    handleInvokeError(error, t('batchCategory.failed'))
  } finally {
    saving.value = false
  }
}
watch(() => props.modelValue, open => {
  if (open) {
    query.value = ''
    selectedIds.value = new Set()
    operation.value = 'add'
    categoryId.value = 'favorite'
  }
})
</script>

<style scoped>
.batch-category-page { height: 100%; min-height: 0; display: flex; flex-direction: column; gap: 10px; }
.batch-toolbar { display: flex; align-items: center; flex-wrap: wrap; gap: 10px; }
.search-input { width: min(320px, 100%); }
.category-select { width: 220px; }
.operation-switch { display: inline-flex; padding: 2px; border-radius: var(--radius-md); background: var(--bg-color-secondary); }
.operation-switch button { padding: 6px 12px; border: 0; border-radius: calc(var(--radius-md) - 2px); color: var(--text-secondary); background: transparent; cursor: pointer; }
.operation-switch button.active { color: var(--text-primary); background: var(--card-bg); box-shadow: var(--shadow-sm); }
.batch-tip { color: var(--text-muted); font-size: 12px; }
.phrase-selection-list { flex: 1; min-height: 0; overflow: auto; border: 1px solid var(--border-color); border-radius: var(--radius-md); }
.phrase-selection-item { min-height: 42px; display: flex; align-items: center; gap: 10px; padding: 7px 12px; border-bottom: 1px solid var(--border-color); cursor: pointer; }
.phrase-selection-item:hover { background: var(--hover-color); }
.phrase-selection-name { flex: 1; min-width: 0; overflow: hidden; text-overflow: ellipsis; white-space: nowrap; }
.phrase-categories { max-width: 45%; color: var(--text-muted); font-size: 12px; overflow: hidden; text-overflow: ellipsis; white-space: nowrap; }
.favorite-mark { color: #f59e0b; }
.empty-result { padding: 36px; text-align: center; color: var(--text-muted); }
</style>
