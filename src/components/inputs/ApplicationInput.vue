<template>
  <div class="application-input">
    <div class="application-items">
      <div
        v-for="(path, idx) in appPaths"
        :key="idx"
        class="application-item"
      >
        <div class="app-preview">
          <span class="app-icon">📱</span>
          <span class="app-name">{{ getAppName(path) }}</span>
        </div>
        <button class="remove-btn" @click="removePath(idx)">×</button>
      </div>
      <div class="add-button" @click="openAppDialog">
        <span class="add-icon">+</span>
        <span class="add-text">{{ placeholder }}</span>
      </div>
    </div>
  </div>
</template>

<script setup>
import { ref, watch } from 'vue'
import { open } from '@tauri-apps/plugin-dialog'
import { summarizeError } from '@/utils/logPrivacy.js'

const props = defineProps({
  modelValue: {
    type: String,
    default: ''
  },
  placeholder: {
    type: String,
    default: '点击选择应用'
  }
})

const emit = defineEmits(['update:modelValue'])

const isTauri = typeof window !== 'undefined' && window.__TAURI_INTERNALS__
const appPaths = ref([])

watch(() => props.modelValue, (newVal) => {
  if (newVal) {
    appPaths.value = newVal.split(';').filter(p => p.trim())
  } else {
    appPaths.value = []
  }
}, { immediate: true })

watch(appPaths, (newPaths) => {
  emit('update:modelValue', newPaths.join(';'))
}, { deep: true })

const getAppName = (path) => {
  if (!path) return ''
  const parts = path.split(/[/\\]/)
  return parts[parts.length - 1] || path
}

const removePath = (index) => {
  appPaths.value.splice(index, 1)
}

const openAppDialog = async () => {
  if (!isTauri) {
    const input = document.createElement('input')
    input.type = 'file'
    input.onchange = (e) => {
      const files = e.target.files
      if (files) {
        for (const file of files) {
          appPaths.value.push(file.name)
        }
      }
    }
    input.click()
    return
  }

  try {
    const selected = await open({
      multiple: true,
      filters: [
        { name: 'Applications', extensions: ['exe', 'app', 'desktop', 'AppImage', 'deb', 'rpm'] },
        { name: 'All Files', extensions: ['*'] }
      ]
    })
    
    if (selected) {
      const paths = Array.isArray(selected) ? selected : [selected]
      for (const path of paths) {
        appPaths.value.push(path)
      }
    }
  } catch (error) {
    console.error('Failed to open file dialog:', summarizeError(error))
  }
}
</script>

<style scoped>
.application-input {
  width: 100%;
}

.application-items {
  display: flex;
  flex-wrap: wrap;
  gap: var(--spacing-sm);
  min-height: 80px;
  padding: var(--spacing-sm-m) var(--spacing-md);
  border: none;
  border-radius: 0;
  background-color: transparent;
  width: 100%;
  box-sizing: border-box;
}

.application-item {
  position: relative;
  width: 60px;
  height: 60px;
  border-radius: var(--border-radius-small);
  overflow: hidden;
  background-color: var(--bg-color);
  border: 1px solid var(--border-color);
}

.app-preview {
  width: 100%;
  height: 100%;
  display: flex;
  flex-direction: column;
  align-items: center;
  justify-content: center;
  padding: var(--spacing-xs);
}

.app-icon {
  font-size: var(--font-size-xl);
}

.app-name {
  font-size: var(--font-size-2xs);
  color: var(--text-muted);
  max-width: 100%;
  overflow: hidden;
  text-overflow: ellipsis;
  white-space: nowrap;
}

.remove-btn {
  position: absolute;
  top: calc(-1 * var(--spacing-xs-m));
  right: calc(-1 * var(--spacing-xs-m));
  width: 16px;
  height: 16px;
  border-radius: 50%;
  background-color: var(--danger-color);
  color: var(--button-bg);
  border: none;
  cursor: pointer;
  font-size: var(--font-size-sm);
  line-height: 1;
  display: flex;
  align-items: center;
  justify-content: center;
}

.remove-btn:hover {
  background-color: var(--danger-color-hover);
}

.add-button {
  width: 60px;
  height: 60px;
  border-radius: var(--border-radius-small);
  border: 2px dashed var(--border-color);
  background-color: transparent;
  cursor: pointer;
  display: flex;
  flex-direction: column;
  align-items: center;
  justify-content: center;
  transition: border-color var(--transition-normal), background-color var(--transition-normal);
}

.add-button:hover {
  border-color: var(--accent-color);
  background-color: var(--active-overlay-color);
}

.add-icon {
  font-size: var(--font-size-2xl);
  color: var(--text-muted);
}

.add-text {
  font-size: var(--font-size-2xs);
  color: var(--text-muted);
  margin-top: var(--spacing-2xs);
}
</style>
