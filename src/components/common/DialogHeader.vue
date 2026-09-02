<template>
  <div class="dialog-header" data-tauri-drag-region :class="{ 'with-actions': showActions }">
    <Button variant="ghost" @click="handleBack" class="back-button" :class="{ 'with-text': showBackText }">
      <ArrowLeft class="w-4 h-4" />
      <span v-if="showBackText" class="back-text">{{ backText }}</span>
    </Button>
    
    <div v-if="title || subtitle" class="header-title">
      <span v-if="title" class="title-text">{{ title }}</span>
      <span v-if="subtitle" class="title-hint">{{ subtitle }}</span>
    </div>
    
    <div v-if="showActions" class="header-actions">
      <slot name="actions">
        <Button 
          v-if="showDynamicPhraseButton" 
          variant="outline"
          :class="{ 'is-active': dynamicPhraseButtonActive }"
          @click="handleDynamicPhraseClick"
        >
          {{ dynamicPhraseButtonText }}
        </Button>
        <Button v-if="showAddButton" variant="outline" @click="handleAdd">
          <Plus class="w-4 h-4" />
          {{ addButtonText }}
        </Button>
      </slot>
    </div>
    <div v-else class="header-spacer"></div>
  </div>
</template>

<script setup>
import { ArrowLeft, Plus } from 'lucide-vue-next'
import { Button } from '@/components/ui/button'

const props = defineProps({
  title: {
    type: String,
    default: ''
  },
  subtitle: {
    type: String,
    default: ''
  },
  backText: {
    type: String,
    default: ''
  },
  showBackText: {
    type: Boolean,
    default: true
  },
  showActions: {
    type: Boolean,
    default: true
  },
  showAddButton: {
    type: Boolean,
    default: false
  },
  addButtonText: {
    type: String,
    default: ''
  },
  showDynamicPhraseButton: {
    type: Boolean,
    default: false
  },
  dynamicPhraseButtonText: {
    type: String,
    default: ''
  },
  dynamicPhraseButtonActive: {
    type: Boolean,
    default: false
  }
})

const emit = defineEmits(['back', 'add', 'dynamicPhraseClick'])

const handleBack = () => {
  emit('back')
}

const handleAdd = () => {
  emit('add')
}

const handleDynamicPhraseClick = () => {
  emit('dynamicPhraseClick')
}
</script>

<style scoped>
.dialog-header {
  display: flex;
  align-items: center;
  justify-content: space-between;
  padding: var(--spacing-md) var(--spacing-lg-m);
  background: var(--list-bg);
  border-bottom: 1px solid var(--border-color);
  z-index: var(--z-dropdown);
  gap: var(--spacing-lg);
  user-select: none;
}

.dialog-header .title-text {
  overflow: hidden;
  text-overflow: ellipsis;
  white-space: nowrap;
  min-width: 0;
}

/* .back-button 基础样式见全局 components.css；此处仅保留差异覆盖 */
.back-button.with-text {
  min-width: 80px;
}

.back-button:hover {
  background: var(--hover-color);
  border-color: var(--accent-color);
  color: var(--accent-color);
}

.back-text {
  font-weight: var(--font-weight-medium);
}

.header-title {
  display: flex;
  flex-direction: column;
  align-items: center;
  gap: var(--spacing-2xs);
  flex: 1;
}

.title-text {
  font-size: var(--font-size-lg);
  font-weight: var(--font-weight-semibold);
  color: var(--fg-color);
}

.title-hint {
  font-size: var(--font-size-sm);
  color: var(--text-muted);
}

.header-actions {
  display: flex;
  align-items: center;
  gap: var(--spacing-md);
  flex-shrink: 0;
  min-width: 80px;
  justify-content: flex-end;
}

.header-spacer {
  flex-shrink: 0;
  min-width: 80px;
}

.header-actions .is-active {
  background: var(--accent-color);
  border-color: var(--accent-color);
  color: var(--white);
}
</style>
