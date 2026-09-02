<template>
  <div class="xml-node">
    <div class="node-line" @click="expanded = !expanded; $emit('select', path)">
      <span>{{ children.length ? (expanded ? '▾' : '▸') : '·' }}</span>
      <strong>&lt;{{ node.nodeName }}&gt;</strong>
      <span v-for="attr in Array.from(node.attributes || [])" :key="attr.name" class="attr">{{ attr.name }}="{{ attr.value }}"</span>
      <span v-if="text" class="text">{{ text }}</span>
    </div>
    <div v-if="expanded" class="children">
      <XmlTreeNode v-for="(child, index) in children" :key="index" :node="child.node" :path="`${path}/${child.node.nodeName}[${child.position}]`" @select="$emit('select', $event)" />
    </div>
  </div>
</template>
<script setup>
import { computed, ref } from 'vue'
const props = defineProps({ node: { type: Object, required: true }, path: { type: String, required: true } })
defineEmits(['select'])
const expanded = ref(true)
const children = computed(() => {
  const counts = {}; return Array.from(props.node.children || []).map(node => ({ node, position: counts[node.nodeName] = (counts[node.nodeName] || 0) + 1 }))
})
const text = computed(() => Array.from(props.node.childNodes || []).filter(n => n.nodeType === Node.TEXT_NODE || n.nodeType === Node.CDATA_SECTION_NODE).map(n => n.textContent.trim()).filter(Boolean).join(' ').slice(0, 120))
</script>
<style scoped>
.node-line { display: flex; gap: var(--spacing-xs); align-items: baseline; padding: 2px; cursor: pointer; font-family: var(--font-mono); }
.node-line:hover { background: var(--hover-color); }.children { margin-left: var(--spacing-lg); border-left: 1px dashed var(--border-color); }.attr { color: var(--accent-color); }.text { color: var(--json-string-color); overflow: hidden; text-overflow: ellipsis; white-space: nowrap; }
</style>
