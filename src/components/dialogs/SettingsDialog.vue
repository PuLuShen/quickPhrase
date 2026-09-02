<template>
  <FullscreenDialog
    :model-value="modelValue"
    :title="t('settings.title')"
    custom-class="settings-dialog"
    header-title=""
    header-subtitle=""
    :show-header-actions="false"
    :show-footer="false"
    @update:model-value="handleClose"
  >
    <div class="settings-content">
      <div class="save-status" :class="`is-${saveStatus}`" aria-live="polite">
        <span>{{ saveStatusText }}</span>
        <Button v-if="saveStatus === 'error'" variant="outline" size="sm" @click="persistSettings">{{ t('ux.retry') }}</Button>
      </div>
      <Tabs v-model="activeTab">
      <TabsList class="settings-tabs-list">
        <TabsTrigger value="appearance">{{ t('settings.appearance') }}</TabsTrigger>
        <TabsTrigger value="window">{{ t('settings.window') }}</TabsTrigger>
        <TabsTrigger value="data">{{ t('settings.data') }}</TabsTrigger>
        <TabsTrigger value="hotkey">{{ t('settings.hotkey') }}</TabsTrigger>
      </TabsList>

      <TabsContent value="appearance">
        <div class="settings-group">
          <div class="settings-form">
            <div class="form-item-with-margin">
              <Label>{{ t('settings.theme') }}</Label>
              <Select v-model="localSettings.theme_name">
                <SelectTrigger class="settings-select">
                  <SelectValue />
                </SelectTrigger>
                <SelectContent>
                  <SelectItem value="dark">{{ t('settings.themeDark') }}</SelectItem>
                  <SelectItem value="forest">{{ t('settings.themeForest') }}</SelectItem>
                  <SelectItem value="twilight">{{ t('settings.themeTwilight') }}</SelectItem>
                  <SelectItem value="deepsea">{{ t('settings.themeDeepSea') }}</SelectItem>
                </SelectContent>
              </Select>
              <div class="form-tip">{{ t('settings.themeTip') }}</div>
            </div>
            <div class="form-item-with-margin">
              <Label>{{ t('settings.language') }}</Label>
              <Select v-model="localSettings.language">
                <SelectTrigger class="settings-select">
                  <SelectValue />
                </SelectTrigger>
                <SelectContent>
                  <SelectItem value="zh_CN">简体中文</SelectItem>
                  <SelectItem value="en_US">English</SelectItem>
                  <SelectItem value="ja_JP">日本語</SelectItem>
                  <SelectItem value="ko_KR">한국어</SelectItem>
                  <SelectItem value="de_DE">Deutsch</SelectItem>
                  <SelectItem value="es_ES">Español</SelectItem>
                  <SelectItem value="ru_RU">Русский</SelectItem>
                </SelectContent>
              </Select>
              <div class="form-tip">{{ t('settings.languageTip') }}</div>
            </div>
            <div class="form-item-with-margin">
              <Label>{{ t('settings.dailyQuote') }}</Label>
              <Textarea
                v-model="localSettings.daily_quote"
                :placeholder="t('settings.dailyQuotePlaceholder')"
                class="daily-quote-input"
                :maxlength="10000"
              />
              <div class="form-tip">{{ t('settings.dailyQuoteTip') }}</div>
            </div>
          </div>
        </div>
      </TabsContent>

      <TabsContent value="window">
        <div class="settings-group">
          <div class="settings-form">
            <div class="form-item-with-margin">
              <Label>{{ t('settings.windowOpacity') }}</Label>
              <div class="flex items-center gap-4 settings-slider">
                <Slider
                  class="flex-1"
                  :model-value="[localOpacity]"
                  :min="30"
                  :max="100"
                  :step="1"
                  @update:model-value="localOpacity = $event[0]"
                />
                <span class="text-sm font-medium w-12 text-center">{{ localOpacity }}%</span>
                <Button variant="outline" size="sm" @click="localOpacity = 100">100%</Button>
              </div>
              <div class="form-tip">{{ t('settings.windowOpacityTip') }}</div>
              <div class="form-tip">{{ t('settings.windowOpacityExtraTip') }}</div>
            </div>
          </div>
        </div>
      </TabsContent>

      <TabsContent value="data">
        <div class="settings-group">
          <div class="settings-form">
            <div class="form-item-with-margin">
              <Label>{{ t('settings.dataPath') }}</Label>
              <div class="backup-path-row">
                <Input
                  v-model="localSettings.data_path"
                  :placeholder="t('settings.dataPathPlaceholder')"
                  class="backup-path-input"
                />
                <Button
                  variant="outline"
                  size="sm"
                  @click="chooseDataPath"
                  class="backup-browse-btn"
                >
                  {{ t('settings.browse') }}
                </Button>
              </div>
              <div class="form-tip">{{ t('settings.dataPathTip') }}</div>
              <div class="form-tip default-dir-tip">
                {{ t('settings.dataPathCurrent') }}: <code class="default-dir-path">{{ currentDataDir || '—' }}</code>
              </div>
              <div class="form-tip text-warning">{{ t('settings.dataPathRestartTip') }}</div>
            </div>
            <div class="data-backup-action">
              <Button variant="secondary" @click="showBackupDialog = true">
                <DatabaseBackup :size="16" />
                {{ t('backupManager.manage') }}
              </Button>
            </div>
          </div>
        </div>
      </TabsContent>

      <TabsContent value="hotkey">
        <div class="settings-group hotkey-settings">
          <div class="form-tip hotkey-description">{{ t('settings.hotkeyDescription') }}</div>

          <div class="hotkey-list">
            <div v-for="hotkey in localHotkeys" :key="hotkey.id" class="hotkey-item">
              <div class="hotkey-config">
                <Switch
                  :model-value="hotkey.enabled"
                  @update:model-value="hotkey.enabled = $event; handleHotkeyToggle(hotkey)"
                  class="hotkey-switch"
                />
                <span v-if="hotkey.id === 'mouse_middle'" class="hotkey-name">
                  {{ t('settings.mouseMiddleClick') }}
                </span>
                <KeyCaptureInput
                  v-else
                  v-model="hotkey.key"
                  :placeholder="t('settings.hotkeyPlaceholder')"
                  :disabled="!hotkey.enabled"
                  :allow-clear="true"
                  @update:model-value="handleHotkeyKeyChange(hotkey)"
                  class="hotkey-input-field"
                />
                <Button
                  v-if="hotkey.id !== 'mouse_middle' && hotkey.id !== localHotkeys[0]?.id"
                  variant="destructive"
                  size="sm"
                  @click="handleDeleteHotkey(hotkey.id)"
                  class="hotkey-delete-btn"
                >
                  <span class="hotkey-delete-icon">−</span>
                </Button>
                <div
                  v-else
                  class="hotkey-delete-placeholder"
                ></div>
              </div>
            </div>
          </div>
          <div v-if="middleMouseEnabled" class="form-tip text-warning">
            {{ t('settings.mouseMiddleExclusiveTip') }}
          </div>

          <!-- 添加自定义快捷键按钮 -->
          <div class="hotkey-add-section">
            <Button @click="handleAddHotkey" class="hotkey-add-btn">
              <span class="hotkey-add-icon">+</span>
              {{ t('settings.addCustomHotkey') }}
            </Button>
          </div>
        </div>
      </TabsContent>
      </Tabs>
    </div>

    <BackupDialog
      v-model="showBackupDialog"
      @restore="handleRestoreFromBackup"
    />
  </FullscreenDialog>
</template>

<script setup>
import { ref, watch, computed, onUnmounted } from 'vue'
import { invoke } from '@tauri-apps/api/core'
import { open } from '@tauri-apps/plugin-dialog'
import { DatabaseBackup } from 'lucide-vue-next'
import { useToast } from '@/components/ui/toast'
import { Button } from '@/components/ui/button'
import { Input } from '@/components/ui/input'
import { Textarea } from '@/components/ui/textarea'
import { Label } from '@/components/ui/label'
import { Switch } from '@/components/ui/switch'
import { Slider } from '@/components/ui/slider'
import { Tabs, TabsList, TabsTrigger, TabsContent } from '@/components/ui/tabs'
import { Select, SelectContent, SelectItem, SelectTrigger, SelectValue } from '@/components/ui/select'
import FullscreenDialog from '../common/FullscreenDialog.vue'
import KeyCaptureInput from '../inputs/KeyCaptureInput.vue'
import BackupDialog from './BackupDialog.vue'
import { handleInvokeError } from '../../utils/errorHandler.js'
import { useI18n } from '../../i18n'
import logger from '../../utils/logger.js'

const { t } = useI18n()
const toast = useToast()

const props = defineProps({
  modelValue: {
    type: Boolean,
    default: false
  },
  initialSettings: {
    type: Object,
    required: true
  }
})

const emit = defineEmits(['update:modelValue', 'save-settings', 'restore-backup'])

const isTauri = typeof window !== 'undefined' && window.__TAURI_INTERNALS__

const activeTab = ref('appearance')
const localSettings = ref({
  ...props.initialSettings,
  window_opacity: props.initialSettings.window_opacity ?? 1.0
})
const localHotkeys = ref([])
const currentDataDir = ref('')
const showBackupDialog = ref(false)
const isHydrating = ref(false)
const saveStatus = ref('saved')
const lastSavedHotkeys = ref([])
let saveTimer = null

const saveStatusText = computed(() => ({
  saving: t('ux.autoSaving'), saved: t('ux.allSettingsSaved'), error: t('ux.saveFailedRetry')
}[saveStatus.value]))

const middleMouseEnabled = computed(() => localHotkeys.value.some(
  hotkey => hotkey.id === 'mouse_middle' && hotkey.enabled
))

const localOpacity = computed({
  get: () => {
    const opacity = localSettings.value.window_opacity
    return opacity !== undefined ? Math.round(opacity * 100) : 100
  },
  set: (value) => {
    localSettings.value.window_opacity = value / 100
  }
})

// 加载快捷键配置
const loadHotkeys = async () => {
  if (!isTauri) return

  try {
    const hotkeys = await invoke('get_hotkeys')
    localHotkeys.value = hotkeys
    lastSavedHotkeys.value = structuredClone(hotkeys)
  } catch (error) {
    logger.error('加载快捷键配置失败:', error)
  }
}

// 处理快捷键启用/禁用
const handleHotkeyToggle = async (hotkey) => {
  if (!isTauri) return

  try {
    await invoke('toggle_hotkey', {
      hotkeyId: hotkey.id,
      enabled: hotkey.enabled
    })
    toast.success(t('settings.hotkeyUpdated'))
  } catch (error) {
    handleInvokeError(error, '更新快捷键状态')
    // 恢复状态
    hotkey.enabled = !hotkey.enabled
  }
}

// 处理快捷键按键变化
const handleHotkeyKeyChange = async (hotkey) => {
  if (!isTauri || !hotkey.key) return

  const normalized = value => value.toLowerCase().replace(/\s+/g, '')
  const conflict = localHotkeys.value.find(item =>
    item.id !== hotkey.id && item.enabled && item.type === 'keyboard' &&
    normalized(item.key || '') === normalized(hotkey.key)
  )
  if (conflict) {
    toast.error(t('ux.hotkeyConflict', { key: hotkey.key }))
    localHotkeys.value = structuredClone(lastSavedHotkeys.value)
    return
  }

  try {
    await invoke('update_hotkeys', {
      hotkeys: localHotkeys.value
    })
    toast.success(t('settings.hotkeyUpdated'))
    lastSavedHotkeys.value = structuredClone(localHotkeys.value)
  } catch (error) {
    handleInvokeError(error, '更新快捷键')
    localHotkeys.value = structuredClone(lastSavedHotkeys.value)
  }
}

// 添加自定义快捷键
const handleAddHotkey = async () => {
  if (!isTauri) return

  const newHotkey = {
    id: `custom_${Date.now()}`,
    type: 'keyboard',
    key: '',
    enabled: true,
    name: t('settings.customHotkey')
  }

  try {
    await invoke('add_hotkey', {
      hotkeyConfig: newHotkey
    })
    localHotkeys.value.push(newHotkey)
    toast.success(t('settings.hotkeyAdded'))
  } catch (error) {
    handleInvokeError(error, '添加快捷键')
  }
}

// 删除快捷键
const handleDeleteHotkey = async (hotkeyId) => {
  if (!isTauri) return

  try {
    await invoke('delete_hotkey', {
      hotkeyId: hotkeyId
    })
    localHotkeys.value = localHotkeys.value.filter(h => h.id !== hotkeyId)
    toast.success(t('settings.hotkeyDeleted'))
  } catch (error) {
    handleInvokeError(error, '删除快捷键')
  }
}

watch(() => props.initialSettings, (newSettings) => {
  isHydrating.value = true
  localSettings.value = {
    ...newSettings,
    window_opacity: newSettings.window_opacity ?? 1.0
  }
  queueMicrotask(() => { isHydrating.value = false })
}, { deep: true })

watch(() => props.modelValue, (newValue) => {
  if (newValue) {
    isHydrating.value = true
    localSettings.value = {
      ...props.initialSettings,
      window_opacity: Math.max(0.3, props.initialSettings.window_opacity ?? 1.0)
    }
    queueMicrotask(() => { isHydrating.value = false })
    loadHotkeys()
    loadDataDir()
  }
})

watch(localSettings, () => {
  if (!props.modelValue || isHydrating.value) return
  emit('save-settings', { ...localSettings.value })
  if (!isTauri) return
  saveStatus.value = 'saving'
  clearTimeout(saveTimer)
  saveTimer = setTimeout(persistSettings, 250)
}, { deep: true })

onUnmounted(() => clearTimeout(saveTimer))

// 选择自定义数据目录（值为空时打开默认数据目录，方便用户确认默认位置）
const chooseDataPath = async () => {
  if (!isTauri) return
  try {
    const selected = await open({
      directory: true,
      multiple: false,
      defaultPath: localSettings.value.data_path || currentDataDir.value || undefined,
    })
    if (selected) {
      localSettings.value.data_path = selected
    }
  } catch (error) {
    handleInvokeError(error, '选择数据目录')
  }
}

// 加载当前生效的数据根目录
const loadDataDir = async () => {
  if (!isTauri) return
  try {
    currentDataDir.value = await invoke('get_data_dir')
  } catch (error) {
    logger.error('获取数据目录失败:', error)
  }
}

// 备份恢复：转发给父组件（App.vue 的 handleImportData 导入）
const handleRestoreFromBackup = (data) => {
  emit('restore-backup', data)
}

const handleClose = () => {
  emit('update:modelValue', false)
}

const persistSettings = async () => {
  const opacityValue = localOpacity.value / 100
  localSettings.value.window_opacity = opacityValue

  if (!isTauri) {
    return
  }
  try {
    const success = await invoke('update_settings', {
      themeName: localSettings.value.theme_name,
      language: localSettings.value.language,
      keepWindowOpen: localSettings.value.keep_window_open,
      useClipboardOutput: localSettings.value.use_clipboard_output,
      passwordLength: localSettings.value.password_length,
      passwordUppercase: localSettings.value.password_uppercase,
      passwordLowercase: localSettings.value.password_lowercase,
      passwordDigits: localSettings.value.password_digits,
      passwordSymbols: localSettings.value.password_symbols,
      passwordExcludeChars: localSettings.value.password_exclude_chars,
      hotkey: localSettings.value.hotkey,
      windowOpacity: opacityValue,
      dataPath: localSettings.value.data_path,
      dailyQuote: localSettings.value.daily_quote ?? '',
    })
    if (success) {
      logger.debug('设置已自动保存')
      saveStatus.value = 'saved'
    } else {
      saveStatus.value = 'error'
      toast.error(t('settings.saveFailed'))
    }
  } catch (error) {
    saveStatus.value = 'error'
    handleInvokeError(error, '保存设置')
  }
}
</script>

<style scoped>
.daily-quote-input {
  min-height: 180px;
  resize: vertical;
  line-height: 1.6;
}

.form-tip {
  font-size: var(--font-size-sm);
  color: var(--text-muted);
  margin-top: var(--spacing-xs);
  line-height: var(--line-height-tight);
}

.text-warning {
  color: var(--warning-foreground);
  background-color: var(--warning-soft);
  padding: var(--spacing-xs) var(--spacing-sm);
  border-radius: var(--border-radius-small);
  border-left: var(--border-width-accent) solid var(--warning-color);
}

.settings-content {
  padding: var(--spacing-lg);
  height: 100%;
  overflow-y: auto;
  max-width: 800px;
  margin: 0 auto;
  box-sizing: border-box;
}

.save-status {
  position: sticky;
  top: 0;
  z-index: 2;
  display: flex;
  justify-content: flex-end;
  align-items: center;
  gap: var(--spacing-sm);
  min-height: 30px;
  color: var(--text-muted);
  font-size: var(--font-size-sm);
  background: var(--bg-color);
}
.save-status.is-saved { color: var(--success-color); }
.save-status.is-error { color: var(--danger-color); }

.settings-group {
  margin-bottom: var(--spacing-xl);
  background-color: transparent;
  border-radius: var(--border-radius);
  padding: var(--spacing-md);
  box-sizing: border-box;
  width: 100%;
}

.settings-form {
  max-width: 100%;
  display: flex;
  flex-direction: column;
  gap: var(--spacing-2xs);
}

.settings-select {
  width: 300px;
  max-width: 100%;
}

.settings-slider {
  width: 350px;
  max-width: 100%;
  margin-top: var(--spacing-xs-m);
  margin-bottom: var(--spacing-xs-m);
}

.settings-tabs-list {
  margin-bottom: var(--spacing-lg);
}

.backup-path-row {
  display: flex;
  gap: var(--spacing-sm);
  align-items: center;
}

.backup-path-input {
  flex: 1;
}

.backup-browse-btn {
  flex-shrink: 0;
}

.backup-now-btn {
  margin-top: var(--spacing-md);
}

.backup-actions-row {
  display: flex;
  gap: var(--spacing-sm);
  align-items: center;
  margin-top: var(--spacing-md);
}
.data-backup-action {
  display: flex;
  justify-content: flex-start;
}

/* 备份目录只读展示（跟随数据目录，不可单独修改） */
.backup-dir-display {
  margin-top: var(--spacing-sm);
}

.default-dir-tip {
  word-break: break-all;
}

.default-dir-path {
  font-family: var(--font-mono);
  font-size: var(--font-size-sm);
  color: var(--accent-color);
  background: var(--hover-color);
  padding: 1px var(--spacing-xs);
  border-radius: var(--border-radius-small);
}

.backup-empty {
  padding: var(--spacing-md);
  text-align: center;
  color: var(--text-muted);
  font-size: var(--font-size-sm);
  background: var(--hover-color);
  border-radius: var(--border-radius);
}

.backup-list {
  display: flex;
  flex-direction: column;
  gap: var(--spacing-xs);
  max-height: 320px;
  overflow-y: auto;
  overscroll-behavior: contain;
}

.backup-item {
  display: flex;
  align-items: center;
  gap: var(--spacing-md);
  padding: var(--spacing-sm) var(--spacing-md);
  background: var(--list-bg);
  border: 1px solid var(--border-color);
  border-radius: var(--border-radius);
  transition: background-color var(--transition-fast), border-color var(--transition-fast);
}

.backup-item:hover {
  background: var(--hover-color);
  border-color: var(--accent-color);
}

.backup-item-info {
  display: flex;
  flex-direction: column;
  gap: 2px;
  flex: 1;
  min-width: 0;
}

.backup-item-name {
  font-size: var(--font-size-base);
  color: var(--fg-color);
}

.backup-item-meta {
  font-size: var(--font-size-sm);
  color: var(--text-muted);
}

.backup-preview-btn {
  flex-shrink: 0;
}

.backup-preview {
  margin-top: var(--spacing-md);
  border: 1px solid var(--border-color);
  border-radius: var(--border-radius);
  background: var(--list-bg);
  overflow: hidden;
}

.backup-preview-header {
  display: flex;
  align-items: center;
  justify-content: space-between;
  padding: var(--spacing-sm) var(--spacing-md);
  background: var(--hover-color);
  border-bottom: 1px solid var(--border-color);
}

.backup-preview-title {
  font-size: var(--font-size-base);
  font-weight: var(--font-weight-semibold);
  color: var(--fg-color);
}

.backup-preview-stats {
  display: flex;
  flex-wrap: wrap;
  gap: var(--spacing-md);
  padding: var(--spacing-sm) var(--spacing-md);
  font-size: var(--font-size-sm);
  color: var(--text-secondary);
}

.backup-preview-list {
  padding: var(--spacing-xs) var(--spacing-md) var(--spacing-md);
}

.backup-preview-label {
  font-size: var(--font-size-sm);
  font-weight: var(--font-weight-medium);
  color: var(--text-secondary);
  margin-bottom: var(--spacing-xs);
}

.backup-preview-items {
  margin: 0;
  padding-left: var(--spacing-lg);
  max-height: 200px;
  overflow-y: auto;
  font-size: var(--font-size-sm);
  color: var(--fg-color);
}

.backup-preview-items li {
  padding: 2px 0;
}

.form-item-with-margin {
  margin-bottom: var(--spacing-lg);
  display: flex;
  flex-direction: column;
  gap: var(--spacing-xs);
}

.hotkey-settings {
  padding: var(--spacing-md);
}

.hotkey-description {
  font-size: var(--font-size-md);
  color: var(--text-muted);
  margin-bottom: var(--spacing-lg-m);
  line-height: var(--line-height-normal);
  padding: 0;
  border-left: none;
}

.hotkey-list {
  display: flex;
  flex-direction: column;
  gap: var(--spacing-xs);
}

.hotkey-item {
  padding: 0;
  background-color: transparent;
  border-radius: var(--border-radius);
  display: flex;
  align-items: center;
}

.hotkey-config {
  display: flex;
  align-items: center;
  gap: var(--spacing-md);
  width: 100%;
  flex-wrap: nowrap;
}

.hotkey-switch {
  flex-shrink: 0;
}

.hotkey-name {
  font-size: var(--font-size-base);
  color: var(--text-primary);
  font-weight: var(--font-weight-medium);
  white-space: nowrap;
  flex: 0 0 auto;
  min-width: 120px;
  min-height: 50px;
  display: flex;
  align-items: center;
}

.hotkey-input-field {
  flex: 1;
  min-width: 200px;
  max-width: 280px;
}

.hotkey-delete-btn {
  flex-shrink: 0;
  padding: var(--spacing-sm) var(--spacing-md);
  min-width: 36px;
}

.hotkey-delete-icon {
  font-size: var(--font-size-lg);
  font-weight: var(--font-weight-light);
}

.hotkey-delete-placeholder {
  flex-shrink: 0;
  width: 36px;
  min-width: 36px;
}

.hotkey-add-section {
  margin-top: var(--spacing-sm);
  display: flex;
  justify-content: center;
}

.hotkey-add-btn {
  display: flex;
  align-items: center;
  gap: var(--spacing-sm);
  padding: var(--spacing-sm-m) var(--spacing-xl);
  background-color: var(--active-overlay-color);
  color: var(--accent-color);
  border: 1px solid var(--accent-color);
  font-size: var(--font-size-base);
}

.hotkey-add-icon {
  font-size: var(--font-size-lg);
  font-weight: var(--font-weight-medium);
}

@media (max-width: 768px) {
  .hotkey-settings {
    padding: var(--spacing-md);
  }

  .hotkey-list {
    gap: var(--spacing-md-m);
  }

  .hotkey-config {
    flex-wrap: nowrap;
    gap: var(--spacing-sm-m);
  }

  .hotkey-name {
    font-size: var(--font-size-md);
    min-width: 100px;
  }

  .hotkey-spacer {
    min-width: 150px;
    max-width: 200px;
  }

  .hotkey-input-field {
    min-width: 150px;
    max-width: 200px;
  }

  .hotkey-delete-btn {
    padding: var(--spacing-xs-m) var(--spacing-sm-m);
    font-size: var(--font-size-base);
  }
}

@media (max-width: 480px) {
  .settings-content {
    padding: var(--spacing-md);
  }

  .hotkey-settings {
    padding: var(--spacing-sm);
  }

  .hotkey-list {
    gap: var(--spacing-md);
  }

  .hotkey-item {
    padding: 0;
  }

  .hotkey-config {
    gap: var(--spacing-sm);
  }

  .hotkey-name {
    font-size: var(--font-size-sm);
    min-width: 90px;
  }

  .hotkey-spacer {
    min-width: 120px;
    max-width: 150px;
  }

  .hotkey-input-field {
    min-width: 120px;
    max-width: 150px;
    font-size: var(--font-size-sm);
  }

  .hotkey-delete-btn {
    padding: var(--spacing-xs-m) var(--spacing-sm);
    font-size: var(--font-size-sm);
  }

  .hotkey-add-btn {
    padding: var(--spacing-sm) 18px;
    font-size: var(--font-size-md);
  }
}

@media (min-width: 769px) {
  .hotkey-config {
    gap: var(--spacing-md);
  }
  
  .hotkey-input-field {
    min-width: 200px;
    max-width: 280px;
  }
  
  .hotkey-spacer {
    min-width: 200px;
    max-width: 280px;
  }
}
</style>
