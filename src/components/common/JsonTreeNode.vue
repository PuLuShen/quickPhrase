<template>
  <div
    class="json-tree-node"
    :class="{ 'search-match': isSearchMatch, 'current-match': isCurrentMatch }"
    :data-json-path="path"
    :style="{ paddingLeft: depth * 16 + 'px' }"
  >
    <!-- 对象或数组节点 -->
    <template v-if="isObject || isArray">
      <div class="node-header" @click="handleToggle">
        <span class="toggle-icon" :class="{ expanded: isExpanded }">
          <ChevronRight class="w-4 h-4" />
        </span>
        <span class="key-name" v-if="keyName">{{ keyName }}:</span>
        <span class="type-badge" :class="nodeType">
          {{ isArray ? '[' + arrayLength + ']' : '{' + objectKeys + '}' }}
        </span>
      </div>
      <div class="node-children" v-if="isExpanded">
        <template v-if="isArray">
          <JsonTreeNode
            v-for="(item, index) in data"
            :key="index"
            :data="item"
            :path="getPathForIndex(index)"
            :depth="depth + 1"
            :expanded-keys="expandedKeys"
            :matching-paths="matchingPaths"
            :current-match-path="currentMatchPath"
            @toggle="$emit('toggle', $event)"
            @select="$emit('select', $event)"
          />
        </template>
        <template v-else>
          <JsonTreeNode
            v-for="key in objectKeyList"
            :key="key"
            :data="data[key]"
            :key-name="formatKey(key)"
            :path="getPathForKey(key)"
            :depth="depth + 1"
            :expanded-keys="expandedKeys"
            :matching-paths="matchingPaths"
            :current-match-path="currentMatchPath"
            @toggle="$emit('toggle', $event)"
            @select="$emit('select', $event)"
          />
        </template>
      </div>
    </template>

    <!-- 基本类型节点 -->
    <template v-else>
      <div class="node-header primitive" @click="handleSelect">
        <span class="toggle-placeholder"></span>
        <span class="key-name" v-if="keyName">{{ keyName }}:</span>
        <span class="value" :class="nodeType">{{ formattedValue }}</span>
      </div>
    </template>
  </div>
</template>

<script setup>
import { computed } from 'vue'
import { ChevronRight } from 'lucide-vue-next'

const props = defineProps({
  data: {
    type: [Object, Array, String, Number, Boolean, null],
    default: null
  },
  keyName: {
    type: String,
    default: ''
  },
  path: {
    type: String,
    default: ''
  },
  depth: {
    type: Number,
    default: 0
  },
  expandedKeys: {
    type: Set,
    default: () => new Set()
  },
  matchingPaths: { type: Array, default: () => [] },
  currentMatchPath: { type: String, default: '' }
})

const emit = defineEmits(['toggle', 'select'])

const isObject = computed(() => {
  return props.data !== null && typeof props.data === 'object' && !Array.isArray(props.data)
})

const isArray = computed(() => {
  return Array.isArray(props.data)
})

const nodeType = computed(() => {
  if (props.data === null) return 'null'
  if (Array.isArray(props.data)) return 'array'
  if (typeof props.data === 'object') return 'object'
  return typeof props.data
})

const isExpanded = computed(() => {
  return props.expandedKeys.has(props.path)
})
const isSearchMatch = computed(() => props.matchingPaths.includes(props.path))
const isCurrentMatch = computed(() => props.currentMatchPath === props.path)

const arrayLength = computed(() => {
  return Array.isArray(props.data) ? props.data.length : 0
})

const objectKeys = computed(() => {
  if (isObject.value) {
    return Object.keys(props.data).length
  }
  return 0
})

const objectKeyList = computed(() => {
  if (isObject.value) {
    return Object.keys(props.data)
  }
  return []
})

const formattedValue = computed(() => {
  if (props.data === null) return 'null'
  if (typeof props.data === 'string') return `"${props.data}"`
  if (typeof props.data === 'boolean') return props.data ? 'true' : 'false'
  return String(props.data)
})

const formatKey = (key) => {
  if (/^[a-zA-Z_$][a-zA-Z0-9_$]*$/.test(key)) {
    return key
  }
  return '"' + key + '"'
}

const getPathForKey = (key) => {
  return /^[A-Za-z_$][\w$]*$/.test(key)
    ? props.path + '.' + key
    : props.path + '[' + JSON.stringify(key) + ']'
}

const getPathForIndex = (index) => {
  return props.path + '[' + index + ']'
}

const handleToggle = () => {
  emit('toggle', props.path)
}

const handleSelect = () => {
  emit('select', props.path)
}
</script>

<style scoped>
.json-tree-node {
  font-family: var(--font-mono);
  font-size: var(--font-size-md);
  line-height: var(--line-height-relaxed);
}

.node-header {
  display: flex;
  align-items: center;
  gap: var(--spacing-xs);
  padding: var(--spacing-2xs) var(--spacing-xs);
  border-radius: var(--border-radius-small);
  cursor: pointer;
  transition: background-color var(--transition-normal);
}

.node-header:hover {
  background-color: var(--hover-color);
}

.node-header.primitive {
  cursor: pointer;
}

.toggle-icon {
  display: flex;
  align-items: center;
  justify-content: center;
  width: 16px;
  height: 16px;
  color: var(--text-muted);
  transition: transform var(--transition-normal);
  flex-shrink: 0;
}

.toggle-icon.expanded {
  transform: rotate(90deg);
}

.toggle-placeholder {
  width: 16px;
  height: 16px;
  flex-shrink: 0;
}

.key-name {
  color: var(--fg-color);
  font-weight: var(--font-weight-medium);
}

.type-badge {
  font-size: var(--font-size-sm);
  padding: 0 var(--spacing-xs);
  border-radius: var(--border-radius-tiny);
  color: var(--text-muted);
}

.type-badge.object {
  color: var(--accent-color);
}

.type-badge.array {
  color: var(--json-string-color);
}

.value {
  padding: 0 var(--spacing-xs);
  border-radius: var(--border-radius-tiny);
}

.value.string {
  color: var(--json-string-color);
}

.value.number {
  color: var(--json-number-color);
}

.value.boolean {
  color: var(--accent-color);
  font-weight: var(--font-weight-medium);
}

.value.null {
  color: var(--text-muted);
  font-style: italic;
}

.node-children {
  border-left: 1px dashed var(--border-color);
  margin-left: var(--spacing-sm);
}
.search-match > .node-header { background: color-mix(in srgb, var(--warning-color, #eab308) 18%, transparent); }
.current-match > .node-header { background: color-mix(in srgb, var(--accent-color) 28%, transparent); outline: 1px solid var(--accent-color); }
</style>
