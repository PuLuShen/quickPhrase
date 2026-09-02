<template>
  <div class="xml-tree">
    <div class="tree-toolbar">
      <Input v-model="query" :placeholder="t('formatter.xpathPlaceholder')" @keydown.enter="runXPath" />
      <Button size="sm" variant="outline" @click="runXPath">XPath</Button>
      <Button v-if="selectedPath" size="sm" variant="ghost" @click="copyPath">{{ t('formatter.copyPath') }}</Button>
    </div>
    <div v-if="xpathMessage" class="xpath-result">{{ xpathMessage }}</div>
    <div class="tree-content" v-if="root">
      <XmlNode :node="root" :path="`/${root.nodeName}[1]`" @select="selectedPath = $event" />
    </div>
  </div>
</template>

<script setup>
import { computed, ref } from 'vue'
import { Button } from '@/components/ui/button'
import { Input } from '@/components/ui/input'
import XmlNode from './XmlTreeNode.vue'
import { useI18n } from '../../i18n'
import { useToast } from '@/components/ui/toast'

const props = defineProps({ xml: { type: String, default: '' } })
const { t } = useI18n(); const toast = useToast()
const selectedPath = ref(''); const query = ref(''); const xpathMessage = ref('')
const documentValue = computed(() => {
  if (!props.xml.trim()) return null
  const doc = new DOMParser().parseFromString(props.xml, 'text/xml')
  return doc.querySelector('parsererror') ? null : doc
})
const root = computed(() => documentValue.value?.documentElement || null)
const runXPath = () => {
  try {
    const doc = documentValue.value
    if (!doc || !query.value.trim()) return
    const result = doc.evaluate(query.value, doc, null, XPathResult.ANY_TYPE, null)
    if (result.resultType === XPathResult.STRING_TYPE) xpathMessage.value = result.stringValue
    else if (result.resultType === XPathResult.NUMBER_TYPE) xpathMessage.value = String(result.numberValue)
    else if (result.resultType === XPathResult.BOOLEAN_TYPE) xpathMessage.value = String(result.booleanValue)
    else { let count = 0; while (result.iterateNext()) count++; xpathMessage.value = t('formatter.xpathMatches', { count }) }
  } catch (error) { xpathMessage.value = error.message }
}
const copyPath = async () => { await navigator.clipboard.writeText(selectedPath.value); toast.success(t('formatter.copied')) }
</script>

<style scoped>
.xml-tree { height: 100%; display: flex; flex-direction: column; min-height: 0; }
.tree-toolbar { display: flex; gap: var(--spacing-xs); margin-bottom: var(--spacing-sm); }
.tree-content { flex: 1; overflow: auto; border: 1px solid var(--border-color); border-radius: var(--border-radius); padding: var(--spacing-sm); }
.xpath-result { font-size: var(--font-size-sm); color: var(--text-muted); margin-bottom: var(--spacing-xs); overflow-wrap: anywhere; }
</style>
