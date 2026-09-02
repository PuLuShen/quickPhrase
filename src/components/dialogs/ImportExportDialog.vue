<template>
  <FullscreenDialog
    :model-value="modelValue"
    :title="t('profile.dataManagement')"
    custom-class="import-export-dialog"
    :header-title="t('importExport.headerTitle')"
    :header-subtitle="t('importExport.headerSubtitle')"
    :show-add-button="false"
    :footer-hint="t('importExport.footerHint')"
    :confirm-text="t('common.confirm')"
    :confirm-icon="Check"
    :show-cancel-button="false"
    @update:model-value="handleDialogClose"
    @confirm="handleConfirm"
  >
    <div class="import-export-content">
      <Tabs v-model="activeTab" class="tabs-container">
        <TabsList class="tabs-list">
          <TabsTrigger value="export">{{ t('profile.exportData') }}</TabsTrigger>
          <TabsTrigger value="import">{{ t('profile.importData') }}</TabsTrigger>
        </TabsList>

        <TabsContent value="export" class="tab-content">
          <div class="export-options">
            <div class="option-group">
              <Label>{{ t('importExport.exportFormat') }}</Label>
              <RadioGroup v-model="exportFormat" class="radio-group">
                <div class="radio-item">
                  <RadioGroupItem value="json" id="export-json" />
                  <Label for="export-json" class="radio-label">
                    {{ t('importExport.jsonFormatDesc') }}
                  </Label>
                </div>
                <div class="radio-item">
                  <RadioGroupItem value="csv" id="export-csv" />
                  <Label for="export-csv" class="radio-label">
                    {{ t('importExport.csvFormatDesc') }}
                  </Label>
                </div>
              </RadioGroup>
            </div>

            <div class="export-summary">
              <p>{{ t('importExport.exportSummary', { categories: categoriesCount, phrases: phrasesCount }) }}</p>
            </div>
          </div>
        </TabsContent>

        <TabsContent value="import" class="tab-content">
          <div class="import-options">
            <div class="file-drop-zone" 
                 :class="{ 'has-file': selectedFile }"
                 @drop.prevent="handleFileDrop" 
                 @dragover.prevent
                 @click="triggerFileInput">
              <input 
                ref="fileInputRef" 
                type="file" 
                accept=".json,.csv" 
                class="file-input" 
                @change="handleFileSelect" />
              <div v-if="!selectedFile" class="drop-zone-content">
                <FileUp :size="48" class="upload-icon" />
                <p>{{ t('importExport.dropZoneHint') }}</p>
                <p class="hint">{{ t('importExport.dropZoneFormatHint') }}</p>
              </div>
              <div v-else class="file-info">
                <FileText :size="32" class="file-icon" />
                <div class="file-details">
                  <p class="file-name">{{ selectedFile.name }}</p>
                  <p class="file-size">{{ formatFileSize(selectedFile.size) }}</p>
                </div>
                <Button variant="ghost" size="sm" @click.stop="clearFile">
                  <X :size="16" />
                </Button>
              </div>
            </div>

            <div v-if="importPreview" class="import-preview">
              <Alert>
                <CheckCircle :size="16" />
                <AlertTitle>{{ t('importExport.importPreviewTitle') }}</AlertTitle>
                <AlertDescription>
                  {{ t('importExport.importPreviewDesc', { categories: importPreview.stats.categoriesCount, phrases: importPreview.stats.phrasesCount }) }}
                </AlertDescription>
              </Alert>
            </div>
          </div>
        </TabsContent>
      </Tabs>
    </div>
  </FullscreenDialog>
</template>

<script setup>
import { ref, watch, nextTick } from 'vue'
import { useToast } from '@/components/ui/toast'
import { Check, X, FileUp, FileText, CheckCircle } from 'lucide-vue-next'
import { Button } from '@/components/ui/button'
import { Label } from '@/components/ui/label'
import { Alert, AlertTitle, AlertDescription } from '@/components/ui/alert'
import { Tabs, TabsList, TabsTrigger, TabsContent } from '@/components/ui/tabs'
import { RadioGroup, RadioGroupItem } from '@/components/ui/radio-group'
import FullscreenDialog from '../common/FullscreenDialog.vue'
import { exportToJson, exportToCsv, importFromJson, importFromCsv, chooseOpenPath, getDefaultBackupDir } from '../../utils/phraseImportExport.js'
import { isTauri } from '../../utils/env.js'
import { useI18n } from '../../i18n'
import { invoke } from '@tauri-apps/api/core'

const { t } = useI18n()
const toast = useToast()

const props = defineProps({
  modelValue: {
    type: Boolean,
    default: false
  },
  categories: {
    type: Array,
    default: () => []
  },
  phrases: {
    type: Array,
    default: () => []
  },
  categoriesCount: {
    type: Number,
    default: 0
  },
  phrasesCount: {
    type: Number,
    default: 0
  },
  backupPath: {
    type: String,
    default: ''
  }
})

const emit = defineEmits(['update:modelValue', 'import-data'])

const activeTab = ref('export')
const exportFormat = ref('json')
const selectedFile = ref(null)
const fileContent = ref(null)
const importPreview = ref(null)
const fileInputRef = ref(null)

watch(() => props.modelValue, (newVal) => {
  if (newVal) {
    activeTab.value = 'export'
    exportFormat.value = 'json'
    clearFile()
  }
})

const handleDialogClose = (value) => {
  emit('update:modelValue', value)
}

const handleConfirm = async () => {
  if (activeTab.value === 'export') {
    const shouldClose = await handleExport()
    if (shouldClose) {
      emit('update:modelValue', false)
    }
  } else if (activeTab.value === 'import') {
    await handleImport()
  }
}

const handleExport = async () => {
  // 导出默认目录：兼容旧 backupPath prop，未传入时使用数据目录下的 backups 文件夹
  const defaultDir = props.backupPath || (await getDefaultBackupDir()) || undefined
  if (exportFormat.value === 'json') {
    const result = await exportToJson(props.categories, props.phrases, defaultDir)
    if (result.cancelled) return false
    if (result.success) {
      toast.success(t('importExport.exportJsonSuccess'))
      return true
    }
    toast.error(t('errors.writeError'))
    return false
  } else {
    const result = await exportToCsv(props.categories, props.phrases, defaultDir)
    if (result.cancelled) return false
    if (result.success) {
      toast.success(t('importExport.exportCsvSuccess'))
      return true
    }
    toast.error(t('errors.writeError'))
    return false
  }
}

const triggerFileInput = async () => {
  // Tauri 环境下使用原生文件对话框，支持默认路径（数据目录下的 backups 文件夹）
  if (isTauri) {
    const defaultDir = props.backupPath || (await getDefaultBackupDir()) || undefined
    const filePath = await chooseOpenPath(
      [
        { name: 'JSON/CSV', extensions: ['json', 'csv'] }
      ],
      defaultDir
    )
    if (filePath) {
      try {
        // 方案A：改用后端命令读取文件（不再依赖前端 fs 权限）
        const content = await invoke('read_text_file', { path: filePath })
        const fileName = filePath.split(/[\\/]/).pop() || 'selected'
        const size = content.length
        // 构造一个类 File 对象供后续流程使用
        const fakeFile = { name: fileName, size, content }
        processFile(fakeFile, content)
      } catch (error) {
        toast.error(t('importExport.fileReadFailed', { message: error.message }))
      }
    }
  } else {
    fileInputRef.value?.click()
  }
}

const handleFileSelect = (e) => {
  const file = e.target.files?.[0]
  if (file) {
    processFile(file)
  }
}

const handleFileDrop = (e) => {
  const file = e.dataTransfer.files?.[0]
  if (file) {
    processFile(file)
  }
}

const processFile = (file, preReadContent) => {
  if (!file.name.endsWith('.json') && !file.name.endsWith('.csv')) {
    toast.warning(t('importExport.unsupportedFormat'))
    return
  }

  selectedFile.value = file
  fileContent.value = preReadContent || null
  previewImport(file)
}

const previewImport = async (file) => {
  try {
    const content = fileContent.value || await readFileContent(file)

    if (file.name.endsWith('.json')) {
      const result = await importFromJson(content, props.categories, props.phrases)
      if (result.success) {
        importPreview.value = result
        toast.success(t('importExport.parseSuccess'))
      } else {
        toast.error(result.message)
        importPreview.value = null
      }
    } else if (file.name.endsWith('.csv')) {
      const result = await importFromCsv(content, props.categories, props.phrases)
      if (result.success) {
        importPreview.value = result
        toast.success(t('importExport.parseSuccess'))
      } else {
        toast.error(result.message)
        importPreview.value = null
      }
    }
  } catch (error) {
    toast.error(t('importExport.fileReadFailed', { message: error.message }))
    importPreview.value = null
  }
}

const handleImport = async () => {
  if (!selectedFile.value) {
    toast.warning(t('importExport.selectFileFirst'))
    return
  }

  try {
    const content = fileContent.value || await readFileContent(selectedFile.value)

    let result
    if (selectedFile.value.name.endsWith('.json')) {
      result = await importFromJson(content, props.categories, props.phrases)
    } else {
      result = await importFromCsv(content, props.categories, props.phrases)
    }

    if (result.success) {
      emit('import-data', {
        categories: result.categories,
        phrases: result.phrases,
        stats: result.stats
      })
      const categoriesSuffix = result.stats.categoriesCount > 0
        ? t('importExport.importSuccessCategoriesSuffix', { count: result.stats.categoriesCount })
        : ''
      toast.success(t('importExport.importSuccessToast', {
        phrases: result.stats.phrasesCount,
        categories: categoriesSuffix
      }))
      emit('update:modelValue', false)
    } else {
      toast.error(result.message)
    }
  } catch (error) {
    toast.error(t('importExport.importFailed', { message: error.message }))
  }
}

const readFileContent = (file) => {
  return new Promise((resolve, reject) => {
    const reader = new FileReader()
    reader.onload = (e) => resolve(e.target.result)
    reader.onerror = reject
    reader.readAsText(file)
  })
}

const clearFile = () => {
  selectedFile.value = null
  fileContent.value = null
  importPreview.value = null
  if (fileInputRef.value) {
    fileInputRef.value.value = ''
  }
}

const formatFileSize = (bytes) => {
  if (bytes < 1024) return bytes + ' B'
  if (bytes < 1024 * 1024) return (bytes / 1024).toFixed(1) + ' KB'
  return (bytes / (1024 * 1024)).toFixed(1) + ' MB'
}
</script>

<style scoped>
.import-export-content {
  padding: var(--spacing-lg);
  height: 100%;
  overflow-y: auto;
}

.tabs-container {
  width: 100%;
}

.tabs-list {
  margin-bottom: var(--spacing-lg-m);
}

.tab-content {
  min-height: 300px;
}

.export-options {
  display: flex;
  flex-direction: column;
  gap: var(--spacing-lg-m);
}

.option-group {
  display: flex;
  flex-direction: column;
  gap: var(--spacing-md);
}

.radio-group {
  display: flex;
  flex-direction: column;
  gap: var(--spacing-md);
}

.radio-item {
  display: flex;
  align-items: center;
  gap: var(--spacing-sm);
  padding: var(--spacing-md);
  border: 1px solid var(--border-color);
  border-radius: var(--border-radius);
  cursor: pointer;
  transition: background-color var(--transition-fast), border-color var(--transition-fast);
}

.radio-item:hover {
  background-color: var(--hover-color);
}

.radio-label {
  font-size: var(--font-size-base);
  cursor: pointer;
  flex: 1;
}

.export-summary {
  padding: var(--spacing-md);
  background-color: var(--hover-color);
  border-radius: var(--border-radius);
  font-size: var(--font-size-base);
  color: var(--fg-color);
}

.import-options {
  display: flex;
  flex-direction: column;
  gap: var(--spacing-lg-m);
}

.file-drop-zone {
  border: 2px dashed var(--border-color);
  border-radius: var(--border-radius);
  padding: var(--spacing-3xl) var(--spacing-lg-m);
  text-align: center;
  cursor: pointer;
  transition: border-color var(--transition-normal), background-color var(--transition-normal);
  position: relative;
}

.file-drop-zone:hover {
  border-color: var(--accent-color);
  background-color: var(--hover-color);
}

.file-drop-zone.has-file {
  border-style: solid;
  border-color: var(--accent-color);
  background-color: var(--hover-color);
  padding: var(--spacing-lg-m);
}

.file-input {
  display: none;
}

.drop-zone-content {
  display: flex;
  flex-direction: column;
  align-items: center;
  gap: var(--spacing-md);
  color: var(--text-secondary);
}

.upload-icon {
  color: var(--accent-color);
  margin-bottom: var(--spacing-sm);
}

.drop-zone-content p {
  margin: 0;
  font-size: var(--font-size-base);
}

.hint {
  font-size: var(--font-size-sm);
  opacity: 0.7;
}

.file-info {
  display: flex;
  align-items: center;
  gap: var(--spacing-md);
}

.file-icon {
  color: var(--accent-color);
}

.file-details {
  flex: 1;
  text-align: left;
}

.file-name {
  margin: 0;
  font-size: var(--font-size-base);
  font-weight: var(--font-weight-medium);
  overflow: hidden;
  text-overflow: ellipsis;
  white-space: nowrap;
}

.file-size {
  margin: var(--spacing-xs) 0 0 0;
  font-size: var(--font-size-sm);
  color: var(--text-secondary);
}

.import-preview {
  margin-top: var(--spacing-md);
}
</style>
