<template>
  <FullscreenDialog
    :model-value="modelValue"
    :title="t('backupManager.title')"
    custom-class="backup-manager-dialog"
    :header-title="t('backupManager.title')"
    :header-subtitle="t('backupManager.subtitle')"
    :show-header-actions="false"
    :show-add-button="false"
    :show-footer="false"
    @update:model-value="handleClose"
  >
    <div class="backup-manager-content">
      <!-- 顶部工具栏 -->
      <div class="backup-toolbar">
        <div class="backup-dir-info">
          <span class="backup-dir-label">{{ t('settings.backupPath') }}:</span>
          <code class="backup-dir-path">{{ backupDir || '—' }}</code>
          <Button variant="outline" size="sm" @click="openBackupDir">
            <FolderOpen :size="14" />
            {{ t('backupManager.openDir') }}
          </Button>
        </div>
        <div class="backup-toolbar-actions">
          <span class="cleanup-label">{{ t('backupManager.cleanup') }}</span>
          <Button variant="outline" size="sm" @click="confirmCleanup(7)">
            {{ t('backupManager.beforeWeek') }}
          </Button>
          <Button variant="outline" size="sm" @click="confirmCleanup(15)">
            {{ t('backupManager.beforeHalfMonth') }}
          </Button>
          <Button variant="outline" size="sm" @click="confirmCleanup(30)">
            {{ t('backupManager.beforeMonth') }}
          </Button>
          <Button variant="secondary" size="sm" @click="backupNow" :disabled="backingUp">
            <RefreshCw :size="14" :class="{ 'is-spinning': backingUp }" />
            {{ backingUp ? t('backupManager.backingUp') : t('settings.backupNow') }}
          </Button>
        </div>
      </div>

      <!-- 双栏：左列表 / 右预览 -->
      <DualPanelLayout class="backup-panels">
        <template #left>
          <div class="backup-panel-left">
            <div class="panel-heading">
              <div>
                <strong>{{ t('backupManager.history') }}</strong>
                <span>{{ t('backupManager.backupCount', { count: files.length }) }}</span>
              </div>
              <Button variant="ghost" size="sm" @click="loadList"><RefreshCw :size="14" /></Button>
            </div>
            <div v-if="files.length === 0" class="backup-empty-panel">
              {{ t('settings.backupEmpty') }}
            </div>
            <div v-else class="backup-file-list">
              <div
                v-for="file in files"
                :key="file.path"
                class="backup-file-item"
                :class="{ 'is-selected': selectedFile?.path === file.path }"
                @click="selectFile(file)"
              >
                <div class="backup-file-name text-truncate">{{ file.name }}</div>
                <div class="backup-file-meta">
                  {{ file.modified || '—' }} · {{ formatFileSize(file.size) }}
                </div>
              </div>
            </div>
          </div>
        </template>

        <template #right>
          <div class="backup-panel-right">
            <!-- 未选中：空状态 -->
            <div v-if="!selectedFile" class="backup-preview-empty">
              <Empty :description="t('backupManager.selectHint')" />
            </div>

            <!-- 选中：预览详情 -->
            <div v-else class="backup-preview">
              <div class="backup-preview-head">
                <div class="preview-title-block">
                  <span class="backup-preview-name text-truncate">{{ selectedFile.name }}</span>
                  <span class="backup-file-meta">{{ selectedFile.modified || '—' }} · {{ formatFileSize(selectedFile.size) }}</span>
                </div>
              </div>

              <div v-if="previewLoading" class="backup-preview-loading">
                {{ t('backupManager.loading') }}...
              </div>
              <div v-else-if="previewError" class="backup-preview-error">
                {{ previewError }}
              </div>
              <template v-else-if="previewData">
                <div class="backup-preview-stats">
                  <div class="backup-stat-item">
                    <span class="backup-stat-label">{{ t('settings.backupExportDate') }}</span>
                    <span class="backup-stat-value">{{ previewData.exportDate || '—' }}</span>
                  </div>
                  <div class="backup-stat-item">
                    <span class="backup-stat-label">{{ t('settings.backupCategoriesCount') }}</span>
                    <span class="backup-stat-value">{{ previewData.categories?.length ?? 0 }}</span>
                  </div>
                  <div class="backup-stat-item">
                    <span class="backup-stat-label">{{ t('settings.backupPhrasesCount') }}</span>
                    <span class="backup-stat-value">{{ previewData.phrases?.length ?? 0 }}</span>
                  </div>
                </div>

                <div class="backup-preview-phrases">
                  <div class="backup-preview-label">{{ t('settings.backupPhraseNames') }}</div>
                  <ul v-if="previewData.phrases && previewData.phrases.length > 0" class="backup-preview-items">
                    <li v-for="p in previewData.phrases.slice(0, 200)" :key="p.id">
                      {{ p.name || t('phrase.unnamed') }}
                    </li>
                  </ul>
                  <div v-else class="backup-preview-no-items">{{ t('backupManager.noPhrases') }}</div>
                </div>

                <div class="backup-restore-tip">{{ t('backupManager.restoreTip') }}</div>
                <div class="backup-preview-actions">
                  <Button variant="destructive" size="sm" @click="confirmDelete(selectedFile)">
                    <Trash2 :size="14" /> {{ t('backupManager.delete') }}
                  </Button>
                  <div class="restore-actions">
                    <Button variant="outline" size="sm" @click="restoreBackup('merge')">
                      <RotateCcw :size="14" /> {{ t('ux.mergeImport') }}
                    </Button>
                    <Button size="sm" @click="restoreBackup('replace')">
                      <RotateCcw :size="14" /> {{ t('ux.completeRestore') }}
                    </Button>
                  </div>
                </div>
              </template>
            </div>
          </div>
        </template>
      </DualPanelLayout>
    </div>
  </FullscreenDialog>
</template>

<script setup>
import { ref, watch, onUnmounted } from 'vue'
import { invoke } from '@tauri-apps/api/core'
import { RefreshCw, FolderOpen, Trash2, RotateCcw } from 'lucide-vue-next'
import { Button } from '@/components/ui/button'
import { Empty } from '@/components/ui/empty'
import FullscreenDialog from '../common/FullscreenDialog.vue'
import DualPanelLayout from '../common/DualPanelLayout.vue'
import { useToast } from '@/components/ui/toast'
import { useConfirmDialog } from '@/components/ui/confirm-dialog'
import { handleInvokeError } from '../../utils/errorHandler.js'
import { autoBackup, getDefaultBackupDir, listBackupFiles, readBackupFile } from '../../utils/phraseImportExport.js'
import { useI18n } from '../../i18n'
import { isTauri } from '../../utils/env.js'
import logger from '../../utils/logger.js'
import { useWindowResize } from '../../composables/useWindowResize.js'

const { t } = useI18n()
const toast = useToast()
const { confirm } = useConfirmDialog()
const { expandWindow, restoreWindow } = useWindowResize()

const props = defineProps({
  modelValue: {
    type: Boolean,
    default: false
  }
})

const emit = defineEmits(['update:modelValue', 'restore'])

const backupDir = ref('')
const files = ref([])
const selectedFile = ref(null)
const previewData = ref(null)
const previewLoading = ref(false)
const previewError = ref('')
const backingUp = ref(false)

const load = async () => {
  previewData.value = null
  selectedFile.value = null
  previewError.value = ''
  if (!isTauri) return
  // 备份目录固定为数据目录下的 backups 文件夹（与应用数据路径统一）
  if (!backupDir.value) {
    backupDir.value = await getDefaultBackupDir()
  }
  await loadList()
}

const loadList = async () => {
  if (!isTauri || !backupDir.value) return
  files.value = await listBackupFiles(backupDir.value)
  // 若当前选中的文件仍在列表中则保持选中，否则清除
  if (selectedFile.value && !files.value.some(f => f.path === selectedFile.value.path)) {
    selectedFile.value = null
    previewData.value = null
  }
}

const selectFile = async (file) => {
  selectedFile.value = file
  previewLoading.value = true
  previewError.value = ''
  previewData.value = null
  try {
    const content = await readBackupFile(file.path)
    if (!content) {
      previewError.value = t('settings.backupPreviewFailed')
      return
    }
    previewData.value = JSON.parse(content)
  } catch (e) {
    logger.error('解析备份文件失败:', e)
    previewError.value = t('settings.backupNoData')
  } finally {
    previewLoading.value = false
  }
}

const backupNow = async () => {
  if (!isTauri || backingUp.value) return
  backingUp.value = true
  try {
    const categories = await invoke('get_categories')
    const phrases = await invoke('get_phrases')
    const result = await autoBackup(backupDir.value, categories, phrases)
    if (result.success) {
      toast.success(t('settings.backupSuccess'))
      await loadList()
      // 自动选中最新备份
      if (files.value.length > 0) {
        await selectFile(files.value[0])
      }
    } else {
      toast.error(result.message || t('settings.backupFailed'))
    }
  } catch (error) {
    handleInvokeError(error, t('settings.backupNow'))
  } finally {
    backingUp.value = false
  }
}

const confirmDelete = async (file) => {
  const confirmed = await confirm({
    title: t('backupManager.deleteTitle'),
    message: t('backupManager.deleteConfirm', { name: file.name }),
    type: 'warning'
  })
  if (!confirmed) return
  try {
    const success = await invoke('delete_backup', { path: file.path })
    if (success) {
      toast.success(t('backupManager.deleted'))
      selectedFile.value = null
      previewData.value = null
      await loadList()
    } else {
      toast.error(t('backupManager.deleteFailed'))
    }
  } catch (error) {
    handleInvokeError(error, t('backupManager.delete'))
  }
}

const confirmCleanup = async (days) => {
  const confirmed = await confirm({
    title: t('backupManager.cleanupTitle'),
    message: t('backupManager.cleanupConfirm', { days }),
    type: 'warning'
  })
  if (!confirmed) return
  try {
    const count = await invoke('cleanup_backups', {
      backupDir: backupDir.value,
      olderThanDays: days
    })
    toast.success(t('backupManager.cleanupSuccess', { count }))
    await loadList()
  } catch (error) {
    handleInvokeError(error, t('backupManager.cleanup'))
  }
}

const restoreBackup = (mode) => {
  if (!previewData.value) return
  if (mode === 'replace' && !window.confirm(t('ux.completeRestoreConfirm'))) return
  emit('restore', {
    mode,
    categories: previewData.value.categories || [],
    phrases: previewData.value.phrases || []
  })
}

const openBackupDir = async () => {
  if (!isTauri || !backupDir.value) return
  try {
    await invoke('open_file_location', { path: backupDir.value })
  } catch (error) {
    handleInvokeError(error, t('backupManager.openDir'))
  }
}

const formatFileSize = (bytes) => {
  if (bytes === undefined || bytes === null) return '—'
  if (bytes < 1024) return `${bytes} B`
  if (bytes < 1024 * 1024) return `${(bytes / 1024).toFixed(1)} KB`
  return `${(bytes / 1024 / 1024).toFixed(2)} MB`
}

watch(() => props.modelValue, async (newVal) => {
  if (newVal) {
    await expandWindow(2)
    await load()
  } else {
    await restoreWindow()
  }
})

const handleClose = async () => {
  await restoreWindow()
  emit('update:modelValue', false)
}
onUnmounted(() => { restoreWindow() })
</script>

<style scoped>
.backup-manager-content {
  display: flex;
  flex-direction: column;
  gap: var(--spacing-md);
  height: 100%;
  min-height: 0;
  overflow: hidden;
  padding: var(--spacing-lg-m);
}

.backup-toolbar {
  display: flex;
  align-items: center;
  justify-content: space-between;
  gap: var(--spacing-md);
  flex-shrink: 0;
  flex-wrap: wrap;
}

.backup-dir-info {
  display: flex;
  align-items: center;
  gap: var(--spacing-sm);
  min-width: 0;
  flex: 1;
}

.backup-dir-label {
  font-size: var(--font-size-sm);
  color: var(--text-secondary);
  flex-shrink: 0;
}

.backup-dir-path {
  font-family: var(--font-mono);
  font-size: var(--font-size-sm);
  color: var(--accent-color);
  background: var(--hover-color);
  padding: 2px var(--spacing-sm);
  border-radius: var(--border-radius-small);
  overflow: hidden;
  text-overflow: ellipsis;
  white-space: nowrap;
  flex: 1;
  min-width: 0;
}

.backup-toolbar-actions {
  display: flex;
  align-items: center;
  gap: var(--spacing-sm);
  flex-shrink: 0;
}

.cleanup-label {
  color: var(--text-secondary);
  font-size: var(--font-size-sm);
  white-space: nowrap;
}

.backup-toolbar-actions .is-spinning {
  animation: backup-spin 1s linear infinite;
}

@keyframes backup-spin {
  from { transform: rotate(0deg); }
  to { transform: rotate(360deg); }
}

.backup-panels {
  flex: 1;
  min-height: 0;
}

.backup-panel-left {
  display: flex;
  flex-direction: column;
  height: 100%;
  min-height: 0;
  border: 1px solid var(--border-color);
  border-radius: var(--border-radius);
  overflow: hidden;
}
.panel-heading {
  display: flex;
  align-items: center;
  justify-content: space-between;
  padding: var(--spacing-sm) var(--spacing-md);
  border-bottom: 1px solid var(--border-color);
  background: var(--hover-color);
}
.panel-heading > div { display: flex; flex-direction: column; gap: 2px; }
.panel-heading span { color: var(--text-muted); font-size: var(--font-size-sm); }

.backup-empty-panel {
  display: flex;
  align-items: center;
  justify-content: center;
  height: 100%;
  color: var(--text-muted);
  font-size: var(--font-size-sm);
  padding: var(--spacing-lg);
}

.backup-file-list {
  flex: 1;
  overflow-y: auto;
  overscroll-behavior: contain;
  padding: var(--spacing-xs);
}

.backup-file-item {
  padding: var(--spacing-sm) var(--spacing-md);
  border-radius: var(--border-radius);
  cursor: pointer;
  transition: background-color var(--transition-fast), border-color var(--transition-fast);
  border: 1px solid transparent;
}

.backup-file-item:hover {
  background: var(--hover-color);
}

.backup-file-item.is-selected {
  background: var(--active-overlay-color);
  border-color: var(--accent-color);
}

.backup-file-name {
  font-size: var(--font-size-base);
  color: var(--fg-color);
}

.backup-file-meta {
  font-size: var(--font-size-sm);
  color: var(--text-muted);
  margin-top: 2px;
}

.backup-panel-right {
  height: 100%;
  min-height: 0;
  border: 1px solid var(--border-color);
  border-radius: var(--border-radius);
  overflow: hidden;
  display: flex;
  flex-direction: column;
}

.backup-preview-empty {
  display: flex;
  align-items: center;
  justify-content: center;
  flex: 1;
  color: var(--text-muted);
}

.backup-preview {
  display: flex;
  flex-direction: column;
  height: 100%;
  min-height: 0;
  padding: var(--spacing-md);
  gap: var(--spacing-md);
  overflow: hidden;
}

.backup-preview-head {
  display: flex;
  align-items: center;
  justify-content: space-between;
  gap: var(--spacing-md);
  flex-shrink: 0;
}

.backup-preview-name {
  font-size: var(--font-size-base);
  font-weight: var(--font-weight-semibold);
  color: var(--fg-color);
  min-width: 0;
}

.backup-preview-actions {
  display: flex;
  align-items: center;
  gap: var(--spacing-sm);
  flex-shrink: 0;
  justify-content: space-between;
  padding-top: var(--spacing-md);
  border-top: 1px solid var(--border-color);
}
.restore-actions { display: flex; gap: var(--spacing-sm); }
.preview-title-block { display: flex; flex-direction: column; gap: 2px; min-width: 0; }

.backup-preview-loading,
.backup-preview-error {
  flex: 1;
  display: flex;
  align-items: center;
  justify-content: center;
  color: var(--text-muted);
  font-size: var(--font-size-base);
}

.backup-preview-error {
  color: var(--danger-color);
}

.backup-preview-stats {
  display: flex;
  gap: var(--spacing-lg);
  flex-shrink: 0;
  padding: var(--spacing-sm) var(--spacing-md);
  background: var(--hover-color);
  border-radius: var(--border-radius);
  flex-wrap: wrap;
}

.backup-stat-item {
  display: flex;
  flex-direction: column;
  gap: 2px;
}

.backup-stat-label {
  font-size: var(--font-size-sm);
  color: var(--text-muted);
}

.backup-stat-value {
  font-size: var(--font-size-base);
  color: var(--fg-color);
  font-weight: var(--font-weight-medium);
}

.backup-preview-phrases {
  flex: 1;
  min-height: 0;
  display: flex;
  flex-direction: column;
  overflow: hidden;
}

.backup-preview-label {
  font-size: var(--font-size-sm);
  font-weight: var(--font-weight-medium);
  color: var(--text-secondary);
  margin-bottom: var(--spacing-xs);
  flex-shrink: 0;
}

.backup-preview-items {
  margin: 0;
  padding-left: var(--spacing-lg);
  overflow-y: auto;
  overscroll-behavior: contain;
  font-size: var(--font-size-sm);
  color: var(--fg-color);
  flex: 1;
}

.backup-preview-items li {
  padding: 2px 0;
}

.backup-preview-no-items {
  color: var(--text-muted);
  font-size: var(--font-size-sm);
}

.backup-restore-tip {
  flex-shrink: 0;
  font-size: var(--font-size-sm);
  color: var(--text-muted);
  padding-top: var(--spacing-sm);
  background: var(--hover-color);
  border-left: 3px solid var(--accent-color);
  padding: var(--spacing-sm) var(--spacing-md);
  border-radius: var(--border-radius-small);
}

.backup-panels:deep(.left-panel) { flex: 0 0 36%; }
.backup-panels:deep(.right-panel) { flex: 1; }
</style>
