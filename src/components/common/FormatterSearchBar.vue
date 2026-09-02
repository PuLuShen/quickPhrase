<template>
  <div class="formatter-search" role="search">
    <Search class="search-icon" :size="16" />
    <Input
      ref="searchInput"
      :model-value="query"
      class="search-input"
      :placeholder="t('formatterSearch.placeholder')"
      @update:model-value="$emit('update:query', $event)"
      @keydown.enter.prevent="$event.shiftKey ? $emit('previous') : $emit('next')"
      @keydown.esc.prevent="$emit('close')"
    />
    <Select :model-value="scope" @update:model-value="$emit('update:scope', $event)">
      <SelectTrigger class="scope-select"><SelectValue /></SelectTrigger>
      <SelectContent>
        <SelectItem value="both">{{ t('formatterSearch.both') }}</SelectItem>
        <SelectItem value="input">{{ t('formatterSearch.input') }}</SelectItem>
        <SelectItem value="output">{{ t('formatterSearch.output') }}</SelectItem>
      </SelectContent>
    </Select>
    <Button size="sm" variant="ghost" :class="{ active: caseSensitive }" :title="t('formatterSearch.matchCase')" @click="$emit('update:caseSensitive', !caseSensitive)">Aa</Button>
    <Button size="sm" variant="ghost" :class="{ active: wholeWord }" :title="t('formatterSearch.wholeWord')" @click="$emit('update:wholeWord', !wholeWord)">Ab</Button>
    <Button size="sm" variant="ghost" :class="{ active: useRegex }" :title="t('formatterSearch.regex')" @click="$emit('update:useRegex', !useRegex)">.*</Button>
    <span class="match-count" :class="{ error: error }">{{ error || (total ? `${current + 1}/${total}` : t('formatterSearch.noMatches')) }}</span>
    <Button size="icon" variant="ghost" :disabled="!total" :title="t('formatterSearch.previous')" @click="$emit('previous')"><ChevronUp :size="16" /></Button>
    <Button size="icon" variant="ghost" :disabled="!total" :title="t('formatterSearch.next')" @click="$emit('next')"><ChevronDown :size="16" /></Button>
    <Button size="icon" variant="ghost" :title="t('common.close')" @click="$emit('close')"><X :size="16" /></Button>
  </div>
</template>

<script setup>
import { nextTick, ref, watch } from 'vue'
import { ChevronDown, ChevronUp, Search, X } from 'lucide-vue-next'
import { Button } from '@/components/ui/button'
import { Input } from '@/components/ui/input'
import { Select, SelectContent, SelectItem, SelectTrigger, SelectValue } from '@/components/ui/select'
import { useI18n } from '../../i18n'

const props = defineProps({
  query: { type: String, default: '' }, scope: { type: String, default: 'both' },
  caseSensitive: Boolean, wholeWord: Boolean, useRegex: Boolean,
  current: { type: Number, default: -1 }, total: { type: Number, default: 0 }, error: { type: String, default: '' }
})
defineEmits(['update:query', 'update:scope', 'update:caseSensitive', 'update:wholeWord', 'update:useRegex', 'next', 'previous', 'close'])
const { t } = useI18n()
const searchInput = ref(null)
watch(() => props.query, () => {}, { immediate: true })
nextTick(() => searchInput.value?.$el?.focus())
</script>

<style scoped>
.formatter-search { display:flex; align-items:center; gap:var(--spacing-xs); padding:var(--spacing-xs) var(--spacing-sm); border:1px solid var(--border-color); border-radius:var(--border-radius); background:var(--hover-color); flex-shrink:0; }
.search-icon { color:var(--text-muted); flex-shrink:0; }.search-input { min-width:180px; flex:1; height:32px; }.scope-select { width:110px; height:32px; }.match-count { min-width:64px; text-align:center; font-size:var(--font-size-sm); color:var(--text-muted); white-space:nowrap; overflow:hidden; text-overflow:ellipsis; }.match-count.error { color:var(--danger-color); max-width:180px; }.active { color:var(--accent-color); background:var(--selected-bg); font-weight:700; }
</style>
