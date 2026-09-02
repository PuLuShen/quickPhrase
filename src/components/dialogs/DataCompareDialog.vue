<template>
  <FullscreenDialog
    :model-value="modelValue"
    :title="title"
    custom-class="data-compare-dialog"
    :header-title="title"
    :header-subtitle="description"
    :show-header-actions="false"
    :confirm-text="confirmButtonText"
    :show-cancel-button="true"
    @update:model-value="handleClose"
    @confirm="handleConfirm"
  >
    <div class="compare-content">
      <!-- 醒目提示框 -->
      <Alert class="migration-alert">
        <AlertTriangle class="h-4 w-4" />
        <AlertDescription>
          {{ t('dataCompare.alertMessage') }}
        </AlertDescription>
      </Alert>

      <!-- 数据统计 -->
      <Table class="stats-table">
        <TableHeader>
          <TableRow>
            <TableHead class="w-[120px]">{{ t('dataCompare.dataSource') }}</TableHead>
            <TableHead class="text-center">{{ t('statusBar.phrases') }}</TableHead>
            <TableHead class="text-center">{{ t('statusBar.category') }}</TableHead>
            <TableHead class="text-center">{{ t('dataCompare.config') }}</TableHead>
          </TableRow>
        </TableHeader>
        <TableBody>
          <TableRow v-for="row in statsTableData" :key="row.label">
            <TableCell class="font-medium">{{ row.label }}</TableCell>
            <TableCell class="text-center">{{ row.phrases }}</TableCell>
            <TableCell class="text-center">{{ row.categories }}</TableCell>
            <TableCell class="text-center">{{ row.config }}</TableCell>
          </TableRow>
        </TableBody>
      </Table>

      <!-- 数据对比标签页 -->
      <Tabs v-model="activeTab" class="compare-tabs">
        <!-- 短语对比 -->
        <TabsContent value="phrases">
          <div class="table-wrapper">
            <Table>
              <TableHeader>
                <TableRow>
                  <TableHead class="w-[50px]">{{ t('dataCompare.select') }}</TableHead>
                  <TableHead class="w-[80px]">{{ t('dataCompare.status') }}</TableHead>
                  <TableHead>{{ t('phrase.name') }}</TableHead>
                  <TableHead class="w-[80px]">{{ t('phrase.type') }}</TableHead>
                  <TableHead>{{ t('phrase.content') }}</TableHead>
                  <TableHead class="w-[100px]">{{ t('phrase.category') }}</TableHead>
                </TableRow>
              </TableHeader>
              <TableBody>
                <TableRow v-for="row in allPhrases" :key="row.id">
                  <TableCell>
                    <Checkbox
                      :checked="isPhraseSelected(row.id)"
                      @update:checked="togglePhraseSelection(row)"
                    />
                  </TableCell>
                  <TableCell>
                    <Tag :variant="getStatusVariant(row.status)" size="sm">
                      {{ getStatusText(row.status) }}
                    </Tag>
                  </TableCell>
                  <TableCell class="max-w-[120px] truncate">{{ row.name }}</TableCell>
                  <TableCell>
                    <Tag :variant="getTypeTagVariant(row.type)" size="sm">
                      {{ getTypeLabel(row.type) }}
                    </Tag>
                  </TableCell>
                  <TableCell class="max-w-[200px] truncate">{{ getContentPreview(row.content) }}</TableCell>
                  <TableCell class="max-w-[100px] truncate">{{ row.categoryName }}</TableCell>
                </TableRow>
              </TableBody>
            </Table>
          </div>
        </TabsContent>

        <!-- 分类对比 -->
        <TabsContent value="categories">
          <div class="table-wrapper">
            <Table>
              <TableHeader>
                <TableRow>
                  <TableHead class="w-[55px]">{{ t('dataCompare.select') }}</TableHead>
                  <TableHead class="w-[120px]">{{ t('dataCompare.status') }}</TableHead>
                  <TableHead>{{ t('phrase.name') }}</TableHead>
                </TableRow>
              </TableHeader>
              <TableBody>
                <TableRow v-for="row in allCategories" :key="row.id">
                  <TableCell>
                    <Checkbox
                      :checked="isCategorySelected(row.id)"
                      @update:checked="toggleCategorySelection(row)"
                    />
                  </TableCell>
                  <TableCell>
                    <Tag :variant="getStatusVariant(row.status)" size="sm">
                      {{ getStatusText(row.status) }}
                    </Tag>
                  </TableCell>
                  <TableCell>{{ row.name }}</TableCell>
                </TableRow>
              </TableBody>
            </Table>
          </div>
        </TabsContent>

        <!-- 配置对比 -->
        <TabsContent value="config">
          <div class="table-wrapper">
            <Table>
              <TableHeader>
                <TableRow>
                  <TableHead class="w-[55px]">{{ t('dataCompare.select') }}</TableHead>
                  <TableHead class="w-[120px]">{{ t('dataCompare.status') }}</TableHead>
                  <TableHead>{{ t('dataCompare.configItem') }}</TableHead>
                  <TableHead>{{ t('dataCompare.sourceValue') }}</TableHead>
                  <TableHead>{{ t('dataCompare.targetValue') }}</TableHead>
                </TableRow>
              </TableHeader>
              <TableBody>
                <TableRow v-for="row in allConfigItems" :key="row.key">
                  <TableCell>
                    <Checkbox
                      :checked="isConfigSelected(row.key)"
                      @update:checked="toggleConfigSelection(row)"
                    />
                  </TableCell>
                  <TableCell>
                    <Tag :variant="getStatusVariant(row.status)" size="sm">
                      {{ getStatusText(row.status) }}
                    </Tag>
                  </TableCell>
                  <TableCell>{{ row.label }}</TableCell>
                  <TableCell class="max-w-[120px] truncate">{{ row.sourceValue }}</TableCell>
                  <TableCell class="max-w-[120px] truncate">{{ row.targetValue }}</TableCell>
                </TableRow>
              </TableBody>
            </Table>
          </div>
        </TabsContent>
      </Tabs>

      <!-- 底部选择计数 -->
      <div class="bottom-selection-count">
        {{ t('dataCompare.selectedCount', { selected: currentSelectionCount, total: currentTotalCount }) }}
      </div>
    </div>
  </FullscreenDialog>
</template>

<script setup>
import { ref, computed, watch } from 'vue'
import { AlertTriangle } from 'lucide-vue-next'
import { Checkbox } from '@/components/ui/checkbox'
import { Tag } from '@/components/ui/tag'
import { Tabs, TabsContent } from '@/components/ui/tabs'
import { Alert, AlertDescription } from '@/components/ui/alert'
import { Table, TableHeader, TableBody, TableHead, TableRow, TableCell } from '@/components/ui/table'
import FullscreenDialog from '../common/FullscreenDialog.vue'
import { useI18n } from '../../i18n'

const { t } = useI18n()

const props = defineProps({
  modelValue: {
    type: Boolean,
    default: false
  },
  title: {
    type: String,
    default: ''
  },
  description: {
    type: String,
    default: ''
  },
  sourceLabel: {
    type: String,
    default: ''
  },
  targetLabel: {
    type: String,
    default: ''
  },
  confirmButtonText: {
    type: String,
    default: ''
  },
  sourceData: {
    type: Object,
    default: () => ({ phrases: [], categories: [], config: {} })
  },
  targetData: {
    type: Object,
    default: () => ({ phrases: [], categories: [], config: {} })
  }
})

const emit = defineEmits(['update:modelValue', 'confirm'])

const activeTab = ref('phrases')
const selectedPhraseIds = ref(new Set())
const selectedCategoryIds = ref(new Set())
const selectedConfigKeys = ref(new Set())

// 配置项标签：使用 computed 以响应语言切换
const configLabels = computed(() => ({
  hotkey: t('settings.hotkey'),
  theme_name: t('settings.theme'),
  keep_window_open: t('dataCompare.keepWindowOpen'),
  language: t('settings.language'),
  password_length: t('password.length'),
  password_uppercase: t('password.uppercase'),
  password_lowercase: t('password.lowercase'),
  password_digits: t('password.numbers'),
  password_symbols: t('password.symbols'),
  password_exclude_chars: t('password.excludeChars')
}))

const sourceStats = computed(() => ({
  phrases: props.sourceData.phrases?.length || 0,
  categories: props.sourceData.categories?.length || 0,
  config: Object.keys(props.sourceData.config || {}).length
}))

const targetStats = computed(() => ({
  phrases: props.targetData.phrases?.length || 0,
  categories: props.targetData.categories?.length || 0,
  config: Object.keys(props.targetData.config || {}).length
}))

const statsTableData = computed(() => [
  {
    label: props.sourceLabel,
    phrases: sourceStats.value.phrases,
    categories: sourceStats.value.categories,
    config: sourceStats.value.config
  },
  {
    label: props.targetLabel,
    phrases: targetStats.value.phrases,
    categories: targetStats.value.categories,
    config: targetStats.value.config
  }
])

const categoryMap = computed(() => {
  const map = {}
  const allCategories = [
    ...(props.sourceData.categories || []),
    ...(props.targetData.categories || [])
  ]
  allCategories.forEach(c => {
    map[c.id] = c.name
  })
  return map
})

const allPhrases = computed(() => {
  const sourcePhrases = props.sourceData.phrases || []
  const targetPhrases = props.targetData.phrases || []
  const targetIdSet = new Set(targetPhrases.map(p => p.id))

  const result = []

  sourcePhrases.forEach(p => {
    if (!targetIdSet.has(p.id)) {
      result.push({
        ...p,
        status: 'added',
        categoryName: categoryMap.value[p.category_id] || t('category.uncategorized')
      })
    }
  })

  sourcePhrases.forEach(sp => {
    const tp = targetPhrases.find(p => p.id === sp.id)
    if (tp) {
      const isModified = sp.name !== tp.name ||
                         sp.content !== tp.content ||
                         sp.category_id !== tp.category_id
      result.push({
        ...sp,
        status: isModified ? 'modified' : 'unchanged',
        categoryName: categoryMap.value[sp.category_id] || t('category.uncategorized')
      })
    }
  })

  return result
})

const allCategories = computed(() => {
  const sourceCategories = props.sourceData.categories || []
  const targetCategories = props.targetData.categories || []
  const targetIdSet = new Set(targetCategories.map(c => c.id))

  const result = []

  sourceCategories.forEach(c => {
    if (!targetIdSet.has(c.id)) {
      result.push({ ...c, status: 'added' })
    }
  })

  sourceCategories.forEach(sc => {
    const tc = targetCategories.find(c => c.id === sc.id)
    if (tc) {
      const isModified = sc.name !== tc.name
      result.push({ ...sc, status: isModified ? 'modified' : 'unchanged' })
    }
  })

  return result
})

const allConfigItems = computed(() => {
  const sourceConfig = props.sourceData.config || {}
  const targetConfig = props.targetData.config || {}

  const result = []
  const allKeys = new Set([...Object.keys(sourceConfig), ...Object.keys(targetConfig)])

  allKeys.forEach(key => {
    if (configLabels.value[key]) {
      const sourceValue = sourceConfig[key]
      const targetValue = targetConfig[key]
      const isModified = sourceValue !== targetValue

      result.push({
        key,
        label: configLabels.value[key],
        sourceValue: String(sourceValue ?? ''),
        targetValue: String(targetValue ?? ''),
        status: isModified ? 'modified' : 'unchanged'
      })
    }
  })

  return result
})

const getStatusVariant = (status) => {
  switch (status) {
    case 'added': return 'success'
    case 'modified': return 'warning'
    case 'deleted': return 'destructive'
    default: return 'secondary'
  }
}

const getStatusText = (status) => {
  switch (status) {
    case 'added': return t('phrase.statusAdded')
    case 'modified': return t('phrase.statusModified')
    case 'deleted': return t('phrase.statusDeleted')
    default: return t('phrase.statusUnchanged')
  }
}

const getTypeLabel = (type) => {
  switch (type) {
    case 'text': return t('phrase.text')
    case 'image': return t('phrase.image')
    case 'file': return t('phrase.file')
    case 'key': return t('phrase.key')
    case 'webpage': return t('phrase.webpage')
    case 'application': return t('phrase.application')
    default: return t('phrase.text')
  }
}

const getTypeTagVariant = (type) => {
  const types = {
    text: 'secondary',
    image: 'success',
    file: 'warning',
    key: 'default',
    webpage: 'destructive',
    application: 'outline'
  }
  return types[type] || 'secondary'
}

const getContentPreview = (content) => {
  if (!content) return ''
  if (Array.isArray(content)) {
    const text = content.map(c => c.text || '').join('\n')
    return text.length > 100 ? text.substring(0, 100) + '...' : text
  }
  if (typeof content === 'object' && content.text) {
    return content.text.length > 100 ? content.text.substring(0, 100) + '...' : content.text
  }
  const str = String(content)
  return str.length > 100 ? str.substring(0, 100) + '...' : str
}

// Selection helpers
const isPhraseSelected = (id) => selectedPhraseIds.value.has(id)
const isCategorySelected = (id) => selectedCategoryIds.value.has(id)
const isConfigSelected = (key) => selectedConfigKeys.value.has(key)

const togglePhraseSelection = (row) => {
  const newSet = new Set(selectedPhraseIds.value)
  if (newSet.has(row.id)) {
    newSet.delete(row.id)
  } else {
    newSet.add(row.id)
  }
  selectedPhraseIds.value = newSet
}

const toggleCategorySelection = (row) => {
  const newSet = new Set(selectedCategoryIds.value)
  if (newSet.has(row.id)) {
    newSet.delete(row.id)
  } else {
    newSet.add(row.id)
  }
  selectedCategoryIds.value = newSet
}

const toggleConfigSelection = (row) => {
  const newSet = new Set(selectedConfigKeys.value)
  if (newSet.has(row.key)) {
    newSet.delete(row.key)
  } else {
    newSet.add(row.key)
  }
  selectedConfigKeys.value = newSet
}

const handleClose = () => {
  emit('update:modelValue', false)
}

const handleConfirm = () => {
  const selectedData = {
    phrases: allPhrases.value
      .filter(p => selectedPhraseIds.value.has(p.id))
      .map(p => ({
        id: p.id,
        name: p.name,
        content: p.content,
        category_id: p.category_id || '',
        hidden: p.hidden || false,
        type: p.type || 'text',
        order: p.order || 0
      })),
    categories: allCategories.value
      .filter(c => selectedCategoryIds.value.has(c.id))
      .map(c => ({
        id: c.id,
        name: c.name,
        order: c.order || 0
      })),
    config: {}
  }

  allConfigItems.value.forEach(item => {
    if (selectedConfigKeys.value.has(item.key)) {
      selectedData.config[item.key] = props.sourceData.config[item.key]
    }
  })

  emit('confirm', selectedData)
  handleClose()
}

const currentSelectionCount = computed(() => {
  switch (activeTab.value) {
    case 'phrases':
      return selectedPhraseIds.value.size
    case 'categories':
      return selectedCategoryIds.value.size
    case 'config':
      return selectedConfigKeys.value.size
    default:
      return 0
  }
})

const currentTotalCount = computed(() => {
  switch (activeTab.value) {
    case 'phrases':
      return allPhrases.value.length
    case 'categories':
      return allCategories.value.length
    case 'config':
      return allConfigItems.value.length
    default:
      return 0
  }
})

watch(() => props.modelValue, (newVal) => {
  if (newVal) {
    // Auto-select non-unchanged items
    const phraseIds = new Set()
    allPhrases.value.filter(p => p.status !== 'unchanged').forEach(p => phraseIds.add(p.id))
    selectedPhraseIds.value = phraseIds

    const categoryIds = new Set()
    allCategories.value.filter(c => c.status !== 'unchanged').forEach(c => categoryIds.add(c.id))
    selectedCategoryIds.value = categoryIds

    const configKeySet = new Set()
    allConfigItems.value.filter(c => c.status !== 'unchanged').forEach(c => configKeySet.add(c.key))
    selectedConfigKeys.value = configKeySet
  }
})
</script>

<style scoped>
.compare-content {
  display: flex;
  flex-direction: column;
  gap: var(--spacing-sm);
  height: 100%;
}

.migration-alert {
  margin-bottom: 0;
}

.stats-table {
  margin: 0;
}

.compare-tabs {
  flex: 1;
  display: flex;
  flex-direction: column;
  overflow: hidden;
}

.table-wrapper {
  max-height: 500px;
  overflow-y: auto;
}

.bottom-selection-count {
  position: absolute;
  bottom: var(--spacing-lg);
  left: var(--spacing-xl);
  font-size: var(--font-size-sm);
  color: var(--text-muted);
  background: var(--card-bg);
  padding: var(--spacing-xs) var(--spacing-md);
  border-radius: var(--border-radius);
  box-shadow: var(--shadow-md);
}
</style>
