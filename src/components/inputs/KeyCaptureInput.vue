<template>
  <div class="key-capture-input">
    <TooltipProvider>
      <Tooltip :open="isFocused">
        <TooltipTrigger as-child>
          <div class="input-wrapper" :class="{ 'is-listening': isFocused }">
            <Input
              :model-value="displayValue"
              readonly
              :placeholder="placeholder"
              :disabled="disabled"
              class="key-input"
              @keydown="handleKeyDown"
              @focus="handleFocus"
              @blur="handleBlur"
            />
            <Button
              v-if="allowClear"
              variant="outline"
              size="sm"
              class="clear-btn"
              :disabled="!modelValue || disabled"
              @click="clearKey"
            >
              {{ t('common.clear') }}
            </Button>
          </div>
        </TooltipTrigger>
        <TooltipContent side="top" class="key-tooltip">
          {{ tooltipText }}
        </TooltipContent>
      </Tooltip>
    </TooltipProvider>
  </div>
</template>

<script setup>
import { ref, computed } from 'vue'
import { useI18n } from '../../i18n'
import { Input } from '@/components/ui/input'
import { Button } from '@/components/ui/button'
import { Tooltip, TooltipContent, TooltipProvider, TooltipTrigger } from '@/components/ui/tooltip'

const { t } = useI18n()

const props = defineProps({
  modelValue: {
    type: String,
    default: ''
  },
  placeholder: {
    type: String,
    default: ''
  },
  disabled: {
    type: Boolean,
    default: false
  },
  allowClear: {
    type: Boolean,
    default: true
  },
  mode: {
    type: String,
    default: 'shortcut',
    validator: (value) => ['shortcut', 'key'].includes(value)
  }
})

const emit = defineEmits(['update:modelValue'])

const isFocused = ref(false)

const displayValue = computed(() => {
  if (!props.modelValue) return ''
  return props.modelValue.replace(/\+/g, ' + ')
})

const tooltipText = computed(() => {
  return props.mode === 'shortcut' 
    ? t('settings.hotkeyListening')
    : t('settings.keyListening')
})

const handleFocus = () => {
  isFocused.value = true
}

const handleBlur = () => {
  isFocused.value = false
}

const handleKeyDown = (e) => {
  if (!isFocused.value) return

  e.preventDefault()
  e.stopPropagation()

  const key = e.key
  const ctrl = e.ctrlKey || e.metaKey
  const shift = e.shiftKey
  const alt = e.altKey

  if (key === 'Control' || key === 'Alt' || key === 'Shift' || key === 'Meta') {
    return
  }

  if (props.mode === 'shortcut') {
    if (!ctrl && !shift && !alt) {
      return
    }
  }

  let keys = []
  if (ctrl) keys.push('Ctrl')
  if (shift) keys.push('Shift')
  if (alt) keys.push('Alt')
  
  let keyName = key.length === 1 ? key.toUpperCase() : key
  const keyMap = {
    'ArrowUp': 'Up',
    'ArrowDown': 'Down',
    'ArrowLeft': 'Left',
    'ArrowRight': 'Right',
    ' ': 'Space',
    'Escape': 'Esc',
    'Delete': 'Delete',
    'Backspace': 'Backspace',
    'Enter': 'Enter',
    'Tab': 'Tab',
    'F1': 'F1',
    'F2': 'F2',
    'F3': 'F3',
    'F4': 'F4',
    'F5': 'F5',
    'F6': 'F6',
    'F7': 'F7',
    'F8': 'F8',
    'F9': 'F9',
    'F10': 'F10',
    'F11': 'F11',
    'F12': 'F12'
  }
  
  if (keyMap[key]) {
    keyName = keyMap[key]
  }
  
  keys.push(keyName)

  const value = keys.join('+')
  emit('update:modelValue', value)
  
  isFocused.value = false
}

const clearKey = () => {
  emit('update:modelValue', '')
}
</script>

<style scoped>
.key-capture-input {
  display: flex;
  flex-direction: column;
  gap: var(--spacing-2xs);
  width: 100%;
  min-height: 40px;
  justify-content: center;
}

.input-wrapper {
  display: flex;
  gap: var(--spacing-xs);
  align-items: center;
  width: 100%;
}

.input-wrapper.is-listening .key-input {
  border-color: var(--accent-color);
}

.key-input {
  flex: 1;
  width: 100%;
  min-height: 40px;
}

.clear-btn {
  flex-shrink: 0;
  padding: var(--spacing-xs) var(--spacing-sm);
  font-size: var(--font-size-sm);
}

.key-tooltip {
  font-size: var(--font-size-sm);
  padding: var(--spacing-xs-m) var(--spacing-sm-m);
  background-color: var(--accent-color);
  color: var(--white);
  border-radius: var(--border-radius-small);
}
</style>
