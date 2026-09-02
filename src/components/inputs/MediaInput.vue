<template>
  <div class="media-input-container">
    <div class="media-items">
      <div
        v-for="(path, idx) in mediaPaths"
        :key="idx"
        class="media-item"
      >
        <div class="media-preview" v-if="type === 'image'">
          <img v-if="getImageUrl(path)" :src="getImageUrl(path)" alt="preview" />
          <span v-else class="preview-placeholder">📷</span>
        </div>
        <div class="file-preview" v-else>
          <span class="file-icon">📄</span>
          <span class="file-name">{{ getFileName(path) }}</span>
        </div>
        <button class="remove-btn" @click="removePath(idx)">×</button>
      </div>
      <div class="add-button" @click="openFileDialog">
        <span class="add-icon">+</span>
        <span class="add-text">{{ placeholder }}</span>
      </div>
    </div>
  </div>
</template>

<script setup>
import { ref, watch } from 'vue'
import { open } from '@tauri-apps/plugin-dialog'
import { convertFileSrc } from '@tauri-apps/api/core'
import { summarizeError } from '@/utils/logPrivacy.js'

const props = defineProps({
  modelValue: {
    type: String,
    default: ''
  },
  type: {
    type: String,
    default: 'image'
  },
  placeholder: {
    type: String,
    default: '点击添加'
  }
})

const emit = defineEmits(['update:modelValue'])

const isTauri = typeof window !== 'undefined' && window.__TAURI_INTERNALS__
const mediaPaths = ref([])

watch(() => props.modelValue, (newVal) => {
  if (newVal) {
    mediaPaths.value = newVal.split(';').filter(p => p.trim())
  } else {
    mediaPaths.value = []
  }
}, { immediate: true })

watch(mediaPaths, (newPaths) => {
  emit('update:modelValue', newPaths.join(';'))
}, { deep: true })

const getFileName = (path) => {
  if (!path) return ''
  const parts = path.split(/[/\\]/)
  return parts[parts.length - 1] || path
}

const getImageUrl = (path) => {
  if (!path) return null
  if (isTauri) {
    try {
      return convertFileSrc(path)
    } catch (error) {
      console.error('Failed to convert file path:', summarizeError(error))
      return null
    }
  }
  return path
}

const removePath = (index) => {
  mediaPaths.value.splice(index, 1)
}

const openFileDialog = async () => {
  if (!isTauri) {
    const input = document.createElement('input')
    input.type = 'file'
    input.multiple = true
    if (props.type === 'image') {
      input.accept = 'image/*'
    }
    input.onchange = (e) => {
      const files = e.target.files
      if (files) {
        for (const file of files) {
          mediaPaths.value.push(file.name)
        }
      }
    }
    input.click()
    return
  }

  try {
    const selected = await open({
      multiple: true,
      filters: props.type === 'image' 
        ? [{ name: 'Images', extensions: ['png', 'jpg', 'jpeg', 'bmp', 'gif'] }]
        : [{ name: 'All Files', extensions: ['*'] }]
    })
    
    if (selected) {
      const paths = Array.isArray(selected) ? selected : [selected]
      for (const path of paths) {
        mediaPaths.value.push(path)
      }
    }
  } catch (error) {
    console.error('Failed to open file dialog:', summarizeError(error))
  }
}
</script>

<style scoped>
.media-input-container {
  width: 100%;
}

.media-items {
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

.media-item {
  position: relative;
  width: 60px;
  height: 60px;
  border-radius: var(--border-radius-small);
  overflow: hidden;
  background-color: var(--bg-color);
  border: 1px solid var(--border-color);
}

.media-preview {
  width: 100%;
  height: 100%;
  display: flex;
  align-items: center;
  justify-content: center;
}

.media-preview img {
  width: 100%;
  height: 100%;
  object-fit: cover;
}

.preview-placeholder {
  font-size: var(--font-size-2xl);
}

.file-preview {
  width: 100%;
  height: 100%;
  display: flex;
  flex-direction: column;
  align-items: center;
  justify-content: center;
  padding: var(--spacing-xs);
}

.file-icon {
  font-size: var(--font-size-xl);
}

.file-name {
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
