<template>
  <div
    class="phrase-select-card"
    :class="{ 'is-selected': selected }"
    role="checkbox"
    :aria-checked="selected"
    :aria-label="phrase.name || t('phrase.unnamed')"
    tabindex="0"
    @click.self="handleSelectChange(!selected)"
    @keydown.enter.prevent="handleSelectChange(!selected)"
    @keydown.space.prevent="handleSelectChange(!selected)"
  >
    <div class="card-header">
      <Checkbox
        :checked="localSelected"
        @update:checked="handleSelectChange"
        class="select-checkbox"
        :aria-label="t('common.select')"
      />
      <Tag :variant="getStatusVariant(status)" size="sm" class="status-tag">
        {{ getStatusText(status) }}
      </Tag>
      <div class="header-info">
        <span class="phrase-name">{{ phrase.name || t('phrase.unnamed') }}</span>
        <Tag :variant="getTypeTagVariant(phrase.type)" size="sm" class="type-tag">
          {{ getTypeLabel(phrase.type) }}
        </Tag>
      </div>
    </div>
    <div class="card-body">
      <div class="phrase-content">
        <template v-if="phrase.type === 'image' || phrase.type === 'file'">
          <div class="media-preview">
            <Image v-if="phrase.type === 'image'" :size="16" class="preview-icon" />
            <FileText v-else :size="16" class="preview-icon" />
            <span>{{ getContentPreview(phrase.content) }}</span>
          </div>
        </template>
        <template v-else-if="phrase.type === 'key'">
          <div class="key-preview">
            <Tag variant="default" size="sm">{{ getContentPreview(phrase.content) }}</Tag>
          </div>
        </template>
        <template v-else-if="phrase.type === 'webpage'">
          <div class="webpage-preview">
            <Link :size="16" class="preview-icon" />
            <span>{{ getContentPreview(phrase.content) }}</span>
          </div>
        </template>
        <template v-else-if="phrase.type === 'application'">
          <div class="app-preview">
            <Monitor :size="16" class="preview-icon" />
            <span>{{ getContentPreview(phrase.content) }}</span>
          </div>
        </template>
        <template v-else>
          <div class="text-preview">{{ getContentPreview(phrase.content) }}</div>
        </template>
      </div>
      <div class="phrase-meta">
        <span class="category-name" v-if="categoryName">
          <Folder :size="14" />
          {{ categoryName }}
        </span>
        <span class="hidden-badge" v-if="phrase.hidden">
          <EyeOff :size="14" />
          {{ t('phrase.hiddenBadge') }}
        </span>
      </div>
    </div>
  </div>
</template>

<script setup>
// TODO M44/M45：getTypeLabel 与 getTypeTagVariant 与 PhraseEditorCard.vue 重复实现，
// 后续应提取到 utils/phraseType.js 中统一管理，避免在多处维护类型映射。
import { computed } from 'vue'
import { Image, FileText, Link, Monitor, Folder, EyeOff } from 'lucide-vue-next'
import { Checkbox } from '@/components/ui/checkbox'
import { Tag } from '@/components/ui/tag'
import { useI18n } from '../i18n'

const { t } = useI18n()

const props = defineProps({
  phrase: {
    type: Object,
    required: true
  },
  status: {
    type: String,
    default: 'unchanged'
  },
  categoryName: {
    type: String,
    default: ''
  },
  selected: {
    type: Boolean,
    default: false
  }
})

const emit = defineEmits(['update:selected'])

const localSelected = computed({
  get: () => props.selected,
  set: (value) => emit('update:selected', value)
})

const handleSelectChange = (value) => {
  emit('update:selected', value)
}

const getStatusVariant = (status) => {
  switch (status) {
    case 'added': return 'success'
    case 'modified': return 'warning'
    case 'deleted': return 'destructive'
    default: return 'default'
  }
}

const getStatusText = (status) => {
  switch (status) {
    case 'added': return t('phrase.statusAdded')
    case 'modified': return t('phrase.statusModified')
    case 'deleted': return t('phrase.statusDeleted')
    default: return t('phrase.statusUnchanged')
  }
}

const getTypeLabel = (type) => {
  const labels = {
    text: t('phrase.text'),
    image: t('phrase.image'),
    file: t('phrase.file'),
    key: t('phrase.key'),
    webpage: t('phrase.webpage'),
    application: t('phrase.application')
  }
  return labels[type] || t('phrase.text')
}

const getTypeTagVariant = (type) => {
  const variants = {
    text: 'default',
    image: 'success',
    file: 'warning',
    key: 'default',
    webpage: 'destructive',
    application: 'secondary'
  }
  return variants[type] || 'default'
}

const getContentPreview = (content) => {
  if (!content) return ''
  if (Array.isArray(content)) {
    const text = content.map(c => c.text || '').join('\n')
    return text.length > 100 ? text.substring(0, 100) + '...' : text
  }
  if (typeof content === 'object' && content.text) {
    return content.text.length > 100 ? content.text.substring(0, 100) + '...' : content.text
  }
  const str = String(content)
  return str.length > 100 ? str.substring(0, 100) + '...' : str
}
</script>

<style scoped>
.phrase-select-card {
  background: var(--list-bg);
  border: 1px solid var(--border-color);
  border-radius: var(--border-radius-large);
  overflow: hidden;
  transition: background-color var(--transition-normal), border-color var(--transition-normal), box-shadow var(--transition-normal);
  cursor: pointer;
  flex-shrink: 0;
  min-height: 120px;
}

.phrase-select-card:hover {
  border-color: var(--accent-color);
  box-shadow: var(--shadow-md);
}

.phrase-select-card:focus-visible {
  outline: var(--border-width-thick) solid var(--accent-color);
  outline-offset: 2px;
}

.phrase-select-card.is-selected {
  border-color: var(--accent-color);
  background: var(--accent-color-light);
}

.card-header {
  display: flex;
  align-items: center;
  gap: var(--spacing-md);
  padding: var(--spacing-sm-m) var(--spacing-lg);
  background: linear-gradient(to right, var(--button-bg), transparent);
  border-bottom: 1px solid var(--border-color);
}

.select-checkbox {
  flex-shrink: 0;
}

.status-tag {
  flex-shrink: 0;
}

.header-info {
  display: flex;
  align-items: center;
  gap: var(--spacing-sm);
  flex: 1;
  min-width: 0;
}

.phrase-name {
  font-weight: var(--font-weight-medium);
  color: var(--fg-color);
  overflow: hidden;
  text-overflow: ellipsis;
  white-space: nowrap;
}

.type-tag {
  flex-shrink: 0;
}

.card-body {
  padding: var(--spacing-md) var(--spacing-lg);
  min-height: 60px;
}

.phrase-content {
  margin-bottom: var(--spacing-sm);
  min-height: 40px;
}

.text-preview {
  font-size: var(--font-size-md);
  color: var(--fg-color);
  line-height: var(--line-height-normal);
  white-space: pre-wrap;
  word-break: break-all;
}

.media-preview,
.key-preview,
.webpage-preview,
.app-preview {
  display: flex;
  align-items: center;
  gap: var(--spacing-sm);
  font-size: var(--font-size-md);
  color: var(--fg-color);
}

.preview-icon {
  color: var(--text-secondary);
  flex-shrink: 0;
}

.phrase-meta {
  display: flex;
  align-items: center;
  gap: var(--spacing-md);
  font-size: var(--font-size-sm);
  color: var(--text-secondary);
}

.category-name {
  display: flex;
  align-items: center;
  gap: var(--spacing-xs);
}

.hidden-badge {
  display: flex;
  align-items: center;
  gap: var(--spacing-xs);
  color: var(--warning-color);
}
</style>
