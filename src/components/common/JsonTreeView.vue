<template>
  <div class="json-tree-view">
    <!-- 工具栏 -->
    <div class="tree-toolbar">
      <div class="flex gap-1">
        <Button size="sm" variant="outline" @click="expandAll">
          {{ t('jsonFormat.expandAll') }}
        </Button>
        <Button size="sm" variant="outline" @click="collapseAll">
          {{ t('jsonFormat.collapseAll') }}
        </Button>
      </div>
      <Input v-model="searchQuery" class="tree-search" :placeholder="t('formatter.searchTree')" @keydown.enter.prevent="navigateMatch($event.shiftKey ? -1 : 1)" />
      <span v-if="searchQuery" class="match-count">{{ matchingPaths.length ? `${currentMatchIndex + 1}/${matchingPaths.length}` : 0 }}</span>
      <Button size="icon" variant="ghost" :disabled="!matchingPaths.length" @click="navigateMatch(-1)"><ChevronUp class="w-4 h-4" /></Button>
      <Button size="icon" variant="ghost" :disabled="!matchingPaths.length" @click="navigateMatch(1)"><ChevronDown class="w-4 h-4" /></Button>
      <div class="path-display" v-if="selectedPath">
        <span class="path-label">{{ t('jsonFormat.path') }}:</span>
        <code class="path-value" @click="copyPath">{{ selectedPath }}</code>
        <Button size="sm" variant="ghost" @click="copyPath">
          <Copy class="w-4 h-4" />
        </Button>
      </div>
    </div>

    <!-- 树状内容 -->
    <div class="tree-content" v-if="parsedData !== null">
      <JsonTreeNode
        :data="parsedData"
        :path="'data'"
        :depth="0"
        :expanded-keys="expandedKeys"
        :matching-paths="matchingPaths"
        :current-match-path="currentMatchPath"
        @toggle="handleToggle"
        @select="handleSelect"
      />
    </div>
    <div class="tree-empty" v-else>
      {{ t('jsonFormat.treeEmpty') }}
    </div>
  </div>
</template>

<script setup>
import { ref, computed, watch } from 'vue'
import { ChevronDown, ChevronUp, Copy } from 'lucide-vue-next'
import { Button } from '@/components/ui/button'
import { Input } from '@/components/ui/input'
import { useToast } from '@/components/ui/toast'
import { summarizeError } from '@/utils/logPrivacy.js'
import JsonTreeNode from './JsonTreeNode.vue'
import { useI18n } from '../../i18n'

const props = defineProps({
  data: {
    type: [Object, Array, String, Number, Boolean, null],
    default: null
  }
})

const emit = defineEmits(['path-select'])

const { t } = useI18n()
const toast = useToast()

const parsedData = computed(() => props.data)
const expandedKeys = ref(new Set(['data']))
const selectedPath = ref('')
const searchQuery = ref('')
const currentMatchIndex = ref(-1)
const currentMatchPath = computed(() => matchingPaths.value[currentMatchIndex.value] || '')

const matchingPaths = computed(() => {
  const query = searchQuery.value.trim().toLowerCase()
  if (!query) return []
  const matches = []
  const visit = (value, path = 'data') => {
    if (matches.length >= 500) return
    if (String(value).toLowerCase().includes(query) || path.toLowerCase().includes(query)) matches.push(path)
    if (value && typeof value === 'object') {
      for (const [key, child] of Object.entries(value)) {
        const childPath = Array.isArray(value) ? `${path}[${key}]` : (/^[A-Za-z_$][\w$]*$/.test(key) ? `${path}.${key}` : `${path}[${JSON.stringify(key)}]`)
        visit(child, childPath)
      }
    }
  }
  visit(parsedData.value)
  return matches
})

watch(matchingPaths, paths => {
  currentMatchIndex.value = paths.length ? 0 : -1
  if (!paths.length) return
  const expanded = new Set(expandedKeys.value)
  for (const path of paths.slice(0, 100)) {
    let current = path
    while (current.length > 4) {
      current = current.replace(/(?:\.[A-Za-z_$][\w$]*|\[[^\]]+\])$/, '')
      expanded.add(current)
    }
  }
  expandedKeys.value = expanded
  requestAnimationFrame(scrollToCurrentMatch)
})

function scrollToCurrentMatch() {
  if (!currentMatchPath.value) return
  const nodes = document.querySelectorAll('[data-json-path]')
  const node = Array.from(nodes).find(item => item.dataset.jsonPath === currentMatchPath.value)
  node?.scrollIntoView({ block: 'center', behavior: 'smooth' })
}

const navigateMatch = direction => {
  if (!matchingPaths.value.length) return
  currentMatchIndex.value = (currentMatchIndex.value + direction + matchingPaths.value.length) % matchingPaths.value.length
  const path = currentMatchPath.value
  if (path) handleSelect(path)
  requestAnimationFrame(scrollToCurrentMatch)
}

// 初始化时展开第一层
watch(() => props.data, (newData) => {
  if (newData !== null && typeof newData === 'object') {
    expandedKeys.value = new Set(['data'])
    // 自动展开第一层子节点
    if (Array.isArray(newData)) {
      newData.slice(0, 10).forEach((_, index) => {
        expandedKeys.value.add(`data[${index}]`)
      })
    } else {
      Object.keys(newData).slice(0, 10).forEach(key => {
        expandedKeys.value.add(`data.${key}`)
      })
    }
  }
}, { immediate: true })

const handleToggle = (path) => {
  if (expandedKeys.value.has(path)) {
    expandedKeys.value.delete(path)
  } else {
    expandedKeys.value.add(path)
  }
  // 触发响应式更新
  expandedKeys.value = new Set(expandedKeys.value)
}

const handleSelect = (path) => {
  selectedPath.value = path
  emit('path-select', path)
}

const expandAll = () => {
  let count = 0
  const collectPaths = (data, path = 'data') => {
    if (++count > 5000) return []
    const paths = [path]
    if (data && typeof data === 'object') {
      if (Array.isArray(data)) {
        data.forEach((item, index) => {
          paths.push(...collectPaths(item, `${path}[${index}]`))
        })
      } else {
        Object.keys(data).forEach(key => {
          const escapedKey = key.includes('.') || key.includes('[') ? `["${key}"]` : `.${key}`
          paths.push(...collectPaths(data[key], path + escapedKey))
        })
      }
    }
    return paths
  }
  
  if (parsedData.value !== null) {
    expandedKeys.value = new Set(collectPaths(parsedData.value))
  }
}

const collapseAll = () => {
  expandedKeys.value = new Set()
}

const copyPath = async () => {
  if (!selectedPath.value) return
  
  try {
    await navigator.clipboard.writeText(selectedPath.value)
    toast.success(t('jsonFormat.pathCopied'))
  } catch (e) {
    console.error('Copy failed:', summarizeError(e))
  }
}
</script>

<style scoped>
.json-tree-view {
  display: flex;
  flex-direction: column;
  height: 100%;
  overflow: hidden;
}

.tree-toolbar {
  display: flex;
  align-items: center;
  gap: var(--spacing-md);
  padding: var(--spacing-sm) var(--spacing-md);
  background-color: var(--hover-color);
  border-radius: var(--border-radius-medium);
  margin-bottom: var(--spacing-sm);
  flex-shrink: 0;
}
.tree-search { max-width: 180px; height: 30px; }
.match-count { font-size: var(--font-size-sm); color: var(--text-muted); }

.path-display {
  display: flex;
  align-items: center;
  gap: var(--spacing-xs-m);
  flex: 1;
  min-width: 0;
}

.path-label {
  font-size: var(--font-size-sm);
  color: var(--text-muted);
  flex-shrink: 0;
}

.path-value {
  font-family: var(--font-mono);
  font-size: var(--font-size-sm);
  background-color: var(--hover-color);
  padding: var(--spacing-2xs) var(--spacing-sm);
  border-radius: var(--border-radius-small);
  cursor: pointer;
  overflow: hidden;
  text-overflow: ellipsis;
  white-space: nowrap;
  max-width: 400px;
}

.path-value:hover {
  background-color: var(--border-color);
}

.tree-content {
  flex: 1;
  overflow: auto;
  padding: var(--spacing-sm);
  background-color: var(--bg-color);
  border: 1px solid var(--border-color);
  border-radius: var(--border-radius-medium);
}

.tree-empty {
  flex: 1;
  display: flex;
  align-items: center;
  justify-content: center;
  color: var(--text-muted);
  font-size: var(--font-size-base);
}
</style>
