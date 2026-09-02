<template>
  <footer class="status-bar">
    <span class="status-item">📁 {{ t('statusBar.category') }}: {{ currentCategoryName }}</span>
    <span class="status-item">📝 {{ t('statusBar.phrases') }}: {{ phrasesCount }}</span>
    <TooltipProvider>
      <Tooltip>
        <TooltipTrigger as-child>
          <span class="status-hint">{{ t('statusBar.usageHintTitle') }}</span>
        </TooltipTrigger>
        <TooltipContent side="top">
          <div class="tooltip-content">
            <div>{{ t('statusBar.usageHint1') }}</div>
            <div>{{ t('statusBar.usageHint2') }}</div>
            <div>{{ t('statusBar.usageHint3') }}</div>
          </div>
        </TooltipContent>
      </Tooltip>
    </TooltipProvider>
  </footer>
</template>

<script setup>
import { Tooltip, TooltipContent, TooltipProvider, TooltipTrigger } from '@/components/ui/tooltip'
import { useI18n } from '../i18n'

const { t } = useI18n()

defineProps({
  currentCategoryName: {
    type: String,
    default: ''
  },
  phrasesCount: {
    type: Number,
    default: 0
  }
})
</script>

<style scoped>
.status-bar {
  height: var(--panel-header-height);
  background: var(--button-bg);
  border-bottom-left-radius: var(--border-radius);
  border-bottom-right-radius: var(--border-radius);
  display: flex;
  align-items: center;
  padding: 0 var(--spacing-lg);
  gap: var(--spacing-lg-m);
  flex-shrink: 0;
  box-shadow: var(--shadow-sm);
  z-index: var(--z-bar);
  transition: box-shadow var(--transition-normal), background-color var(--transition-normal);
}

.status-item {
  color: var(--text-secondary);
  font-size: var(--font-size-xs);
  padding: var(--spacing-xs) var(--spacing-sm);
  border-radius: var(--border-radius-small);
  background-color: var(--hover-color);
  transition: background-color var(--transition-fast), color var(--transition-fast);
  overflow: hidden;
  text-overflow: ellipsis;
  white-space: nowrap;
  max-width: 60vw;
}

.status-item:hover {
  background-color: var(--hover-color-strong);
  color: var(--text-primary);
}

.status-hint {
  margin-left: auto;
  color: var(--button-fg);
  font-size: var(--font-size-xs);
  cursor: help;
  padding: var(--spacing-xs) var(--spacing-sm);
  border-radius: var(--border-radius-small);
  transition: color var(--transition-fast), background-color var(--transition-fast), transform var(--transition-fast);
}

.status-hint:hover {
  color: var(--accent-color);
  background-color: var(--accent-color-light);
  transform: translateY(-1px);
  box-shadow: var(--shadow-sm);
}

.tooltip-content {
  line-height: var(--line-height-relaxed);
}

.tooltip-content div {
  white-space: nowrap;
}
</style>
