<template>
  <FullscreenDialog
    :model-value="modelValue"
    :title="t('about.title')"
    custom-class="about-dialog"
    header-title=""
    header-subtitle=""
    :show-header-actions="false"
    :confirm-text="t('common.confirm')"
    :show-cancel-button="false"
    @update:model-value="handleClose"
    @confirm="handleClose"
  >
    <div class="about-content">
      <div class="app-logo">📝</div>
      <h2>{{ t('about.appName') }}</h2>
      <p class="version">{{ t('about.version') }} {{ version }}</p>
      <Separator />
      <p class="description">{{ t('about.description') }}</p>
      <Separator />
      <p class="website">
        <span class="website-label">{{ t('about.website') }}：</span>
        <a href="javascript:;" class="website-link" @click="openWebsite">
          {{ t('about.websiteUrl') }}
        </a>
      </p>
      <Separator />
      <p class="copyright">{{ t('about.copyright', { year: new Date().getFullYear() }) }}</p>
      <Separator />
      <div class="log-section">
        <p class="log-title">{{ t('about.logInfo') }}</p>
        <p v-if="logDir" class="log-path">
          <span class="log-label">{{ t('about.logDir') }}：</span>
          <span class="log-value" :title="logDir">{{ logDir }}</span>
        </p>
        <Button v-if="logDir" size="sm" variant="outline" class="log-btn" @click="openLogDir">
          {{ t('about.openLogDir') }}
        </Button>
        <p v-else class="log-path log-loading">{{ t('about.loading') }}</p>
      </div>
    </div>
  </FullscreenDialog>
</template>

<script setup>
import { ref, onMounted } from 'vue'
import { useI18n } from '../../i18n'
import { invoke } from '@tauri-apps/api/core'
import { open } from '@tauri-apps/plugin-shell'
import FullscreenDialog from '../common/FullscreenDialog.vue'
import { Separator } from '@/components/ui/separator'
import { Button } from '@/components/ui/button'
import logger from '../../utils/logger.js'

const { t } = useI18n()

const props = defineProps({
  modelValue: {
    type: Boolean,
    default: false
  }
})

const version = ref('2.0.0')
const logDir = ref('')

onMounted(async () => {
  try {
    version.value = await invoke('get_app_version')
  } catch (error) {
    logger.error('获取版本号失败:', error)
  }
  try {
    logDir.value = await invoke('get_log_dir')
  } catch (error) {
    logger.error('获取日志目录失败:', error)
  }
})

const emit = defineEmits(['update:modelValue'])

const handleClose = () => {
  emit('update:modelValue', false)
}

const openWebsite = async () => {
  try {
    await open('https://github.com/PuLuShen/quickPhrase')
  } catch (error) {
    logger.error('打开网站失败:', error)
  }
}

const openLogDir = async () => {
  if (!logDir.value) return
  try {
    await invoke('open_file_location', { path: logDir.value })
  } catch (error) {
    logger.error('打开日志目录失败:', error)
  }
}
</script>

<style scoped>
.about-content {
  text-align: center;
  padding: var(--spacing-3xl) var(--spacing-lg-m);
}

.app-logo {
  font-size: var(--font-size-4xl);
  margin-bottom: var(--spacing-lg);
}

.about-content h2 {
  margin: 0 0 var(--spacing-sm);
  color: var(--fg-color);
}

.version {
  color: var(--text-muted);
  font-size: var(--font-size-base);
  margin: 0;
}

.description {
  color: var(--fg-color);
  margin: var(--spacing-lg) 0 var(--spacing-sm);
}

.copyright {
  color: var(--text-muted);
  font-size: var(--font-size-sm);
  margin: 0;
}

.website {
  color: var(--fg-color);
  font-size: var(--font-size-base);
  margin: 0;
  display: flex;
  justify-content: center;
  align-items: center;
  gap: var(--spacing-xs);
}

.website-label {
  color: var(--text-secondary);
}

.website-link {
  color: var(--accent-color);
  text-decoration: none;
  cursor: pointer;
  transition: opacity var(--transition-normal);
}

.website-link:hover {
  opacity: 0.8;
  text-decoration: underline;
}

.log-section {
  margin: 0;
  text-align: center;
}

.log-title {
  color: var(--text-secondary);
  font-size: var(--font-size-base);
  font-weight: var(--font-weight-medium);
  margin: 0 0 var(--spacing-sm);
}

.log-path {
  color: var(--text-muted);
  font-size: var(--font-size-sm);
  margin: 0 0 var(--spacing-sm);
  word-break: break-all;
}

.log-label {
  color: var(--text-secondary);
}

.log-value {
  font-family: monospace;
}

.log-loading {
  font-style: italic;
}

.log-btn {
  margin-top: var(--spacing-xs);
}
</style>
