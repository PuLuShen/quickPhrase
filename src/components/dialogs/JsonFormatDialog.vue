<template>
  <FullscreenDialog
    :model-value="modelValue"
    :title="t('jsonFormat.title')"
    custom-class="json-format-dialog"
    :header-title="t('jsonFormat.title')"
    header-subtitle=""
    :show-header-actions="false"
    :show-window-controls="true"
    confirm-text=""
    :show-cancel-button="false"
    :show-footer="false"
    @update:model-value="handleClose"
  >
    <div class="json-format-content" @keydown="handleDialogKeydown">
      <FormatterSearchBar
        v-if="search.visible.value"
        v-model:query="search.query.value"
        v-model:scope="search.scope.value"
        v-model:case-sensitive="search.caseSensitive.value"
        v-model:whole-word="search.wholeWord.value"
        v-model:use-regex="search.useRegex.value"
        :current="search.currentIndex.value"
        :total="search.matches.value.length"
        :error="search.error.value"
        @next="search.next"
        @previous="search.previous"
        @close="search.close"
      />
      <DualPanelLayout>
        <template #left>
          <div class="panel-section">
            <div class="section-label">
              <span>{{ t('jsonFormat.input') }}</span>
              <Button size="sm" variant="ghost" @click="search.open"><Search :size="15" /> Ctrl+F</Button>
            </div>
            <Textarea
              ref="inputRef"
              v-model="inputText"
              :placeholder="t('jsonFormat.inputPlaceholder')"
              class="code-textarea"
              @keydown="handleKeydown"
            />
          </div>
        </template>

        <template #right>
          <div class="panel-section">
            <div class="section-label">
              <span>{{ t('jsonFormat.output') }}</span>
              <div class="output-actions">
                <!-- 模式切换 -->
                <RadioGroup v-model="viewMode" class="flex items-center gap-2">
                  <div class="flex items-center gap-1.5">
                    <RadioGroupItem value="text" />
                    <Label class="cursor-pointer text-xs">{{ t('jsonFormat.textMode') }}</Label>
                  </div>
                  <div class="flex items-center gap-1.5">
                    <RadioGroupItem value="tree" />
                    <Label class="cursor-pointer text-xs">{{ t('jsonFormat.treeMode') }}</Label>
                  </div>
                </RadioGroup>
                <Button
                  v-if="viewMode === 'text' && outputText"
                  size="sm"
                  @click="handleCopy"
                >
                  {{ t('jsonFormat.copy') }}
                </Button>
              </div>
            </div>

            <!-- 文本模式 -->
            <Textarea
              v-if="viewMode === 'text'"
              ref="outputRef"
              v-model="outputText"
              readonly
              :placeholder="t('jsonFormat.outputPlaceholder')"
              class="code-textarea"
            />

            <!-- 树状模式 -->
            <JsonTreeView
              v-else
              :data="parsedOutput"
              @path-select="handlePathSelect"
            />
          </div>
        </template>
      </DualPanelLayout>

      <div class="format-options">
        <div class="option-group">
          <span class="option-label">{{ t('jsonFormat.indentSize') }}:</span>
          <Select v-model="formatOptions.indentSize">
            <SelectTrigger class="w-[120px]">
              <SelectValue />
            </SelectTrigger>
            <SelectContent>
              <SelectItem :value="2">{{ t('jsonFormat.indent2Spaces') }}</SelectItem>
              <SelectItem :value="4">{{ t('jsonFormat.indent4Spaces') }}</SelectItem>
              <SelectItem value="tab">{{ t('jsonFormat.indentTab') }}</SelectItem>
            </SelectContent>
          </Select>
        </div>

        <div class="option-group">
          <div class="flex items-center gap-2">
            <Checkbox
              :checked="formatOptions.sortKeys"
              @update:checked="formatOptions.sortKeys = $event"
              id="sort-keys"
            />
            <Label for="sort-keys" class="cursor-pointer">{{ t('jsonFormat.sortKeys') }}</Label>
          </div>
        </div>

        <div class="option-group">
          <div class="flex items-center gap-2">
            <Checkbox
              :checked="formatOptions.escapeUnicode"
              @update:checked="formatOptions.escapeUnicode = $event"
              id="escape-unicode"
            />
            <Label for="escape-unicode" class="cursor-pointer">{{ t('jsonFormat.escapeUnicode') }}</Label>
          </div>
        </div>
        <div class="option-group flex items-center gap-2">
          <Checkbox :checked="formatOptions.autoFormat" @update:checked="formatOptions.autoFormat = $event" id="auto-json" />
          <Label for="auto-json" class="cursor-pointer">{{ t('formatter.autoFormat') }}</Label>
        </div>
      </div>

      <div class="json-actions">
        <Button @click="handleFormat">
          {{ t('jsonFormat.format') }}
        </Button>
        <Button variant="secondary" @click="handleMinify">
          {{ t('jsonFormat.minify') }}
        </Button>
        <Button variant="outline" @click="handleClear">
          {{ t('jsonFormat.clear') }}
        </Button>
        <Button v-if="lastCleared" variant="ghost" @click="undoClear">{{ t('ux.undo') }}</Button>
        <Button variant="outline" :disabled="!outputText" @click="applyOutput">{{ t('formatter.useOutput') }}</Button>
        <Button variant="outline" :disabled="!outputText" @click="swapInputOutput">{{ t('formatter.swap') }}</Button>
        <Button variant="outline" @click="convertToXml">{{ t('formatter.jsonToXml') }}</Button>
      </div>

      <Alert v-if="unsafeIntegers.length" class="precision-warning">
        <AlertTriangle class="h-4 w-4" />
        <AlertTitle>{{ t('formatter.bigIntegerWarning', { count: unsafeIntegers.length }) }}</AlertTitle>
        <AlertDescription>{{ unsafeIntegers.slice(0, 3).join(', ') }}</AlertDescription>
      </Alert>
      <div v-if="parsedOutput !== null" class="document-stats">
        {{ t('documentStats.json', { size: inputText.length, nodes: jsonStats.nodes, depth: jsonStats.depth }) }}
      </div>

      <div v-if="errorMessage" class="error-message">
        <Alert variant="destructive">
          <AlertCircle class="h-4 w-4" />
          <AlertTitle>{{ errorMessage }}</AlertTitle>
          <AlertDescription v-if="errorDetail">
            <div class="error-detail">{{ errorDetail }}</div>
          </AlertDescription>
        </Alert>
      </div>
    </div>
  </FullscreenDialog>
</template>

<script setup>
import { ref, reactive, watch, onUnmounted, computed } from 'vue'
import { AlertCircle, AlertTriangle, Search } from 'lucide-vue-next'
import { Button } from '@/components/ui/button'
import { Label } from '@/components/ui/label'
import { Checkbox } from '@/components/ui/checkbox'
import { Textarea } from '@/components/ui/textarea'
import { RadioGroup, RadioGroupItem } from '@/components/ui/radio-group'
import { Select, SelectContent, SelectItem, SelectTrigger, SelectValue } from '@/components/ui/select'
import { Alert, AlertTitle, AlertDescription } from '@/components/ui/alert'
import FullscreenDialog from '../common/FullscreenDialog.vue'
import DualPanelLayout from '../common/DualPanelLayout.vue'
import JsonTreeView from '../common/JsonTreeView.vue'
import FormatterSearchBar from '../common/FormatterSearchBar.vue'
import { useI18n } from '../../i18n'
import { useWindowResize } from '../../composables/useWindowResize'
import { useToast } from '@/components/ui/toast'
import { parseJsonDetailed, stringifyJson, restoreProtectedIntegers } from '../../utils/jsonFormatter'
import { jsonValueToXml } from '../../utils/dataConversion'
import { useFormatterSearch } from '../../composables/useFormatterSearch'

const props = defineProps({
  modelValue: {
    type: Boolean,
    default: false
  }
})

const emit = defineEmits(['update:modelValue'])

const { t } = useI18n()
const { enterToolMode, exitToolMode } = useWindowResize()
const toast = useToast()

const inputText = ref('')
const outputText = ref('')
const errorMessage = ref('')
const errorDetail = ref('')
const viewMode = ref('text') // 'text' | 'tree'
const parsedOutput = ref(null)
const inputRef = ref(null)
const outputRef = ref(null)
const unsafeIntegers = ref([])
const lastCleared = ref('')
let autoTimer = null
const jsonStats = computed(() => {
  let nodes = 0; let depth = 0
  const visit = (value, level) => {
    nodes++; depth = Math.max(depth, level)
    if (value && typeof value === 'object') Object.values(value).forEach(child => visit(child, level + 1))
  }
  if (parsedOutput.value !== null) visit(parsedOutput.value, 1)
  return { nodes, depth }
})
const searchDocuments = computed(() => [
  { id: 'input', text: inputText.value, getElement: () => inputRef.value?.$el },
  { id: 'output', text: outputText.value, activate: () => { viewMode.value = 'text' }, getElement: () => outputRef.value?.$el }
])
const search = useFormatterSearch(searchDocuments)

const formatOptions = reactive({
  indentSize: 2,
  sortKeys: false,
  escapeUnicode: false,
  autoFormat: false
})

watch(() => props.modelValue, async (newVal) => {
  if (newVal) {
    inputText.value ||= localStorage.getItem('quickPhrase.formatter.jsonDraft') || ''
    try { Object.assign(formatOptions, JSON.parse(localStorage.getItem('quickPhrase.formatter.jsonOptions') || '{}')) } catch { /* ignore invalid legacy settings */ }
    await enterToolMode()
  } else {
    await exitToolMode()
  }
})

watch(inputText, value => {
  localStorage.setItem('quickPhrase.formatter.jsonDraft', value)
  if (!formatOptions.autoFormat || !value.trim()) return
  clearTimeout(autoTimer)
  autoTimer = setTimeout(handleFormat, 400)
})
watch(formatOptions, value => localStorage.setItem('quickPhrase.formatter.jsonOptions', JSON.stringify(value)), { deep: true })
onUnmounted(() => clearTimeout(autoTimer))
onUnmounted(() => { exitToolMode() })

const handleClose = async () => {
  await exitToolMode()
  emit('update:modelValue', false)
}

const getIndent = () => {
  return formatOptions.indentSize === 'tab' ? '\t' : ' '.repeat(formatOptions.indentSize)
}

const handleFormat = () => {
  errorMessage.value = ''
  errorDetail.value = ''

  if (!inputText.value.trim()) {
    errorMessage.value = t('jsonFormat.emptyInput')
    outputText.value = ''
    parsedOutput.value = null
    return
  }

  const result = parseJsonDetailed(inputText.value)

  if (!result.success) {
    errorMessage.value = t('jsonFormat.invalidJson')

    if (result.line && result.column) {
      errorDetail.value = t('jsonFormat.errorPosition', {
        line: result.line,
        column: result.column
      }) + '\n' + t('jsonFormat.errorDetail') + ': ' + result.error

      const lines = inputText.value.split('\n')
      if (result.line <= lines.length) {
        const errorLine = lines[result.line - 1]
        errorDetail.value += '\n\n' + t('jsonFormat.errorLine') + ' ' + result.line + ':\n' + errorLine
      }
    } else {
      errorDetail.value = t('jsonFormat.errorDetail') + ': ' + result.error
    }

    outputText.value = ''
    parsedOutput.value = null
    if (result.position !== null) requestAnimationFrame(() => {
      const textarea = inputRef.value?.$el
      textarea?.focus(); textarea?.setSelectionRange(result.position, result.position + 1)
    })
    return
  }

  try {
    unsafeIntegers.value = result.unsafeIntegers
    outputText.value = restoreProtectedIntegers(stringifyJson(result.data, { indent: getIndent(), sortKeys: formatOptions.sortKeys, unicodeEscaped: formatOptions.escapeUnicode }), result.protectedValues)
    parsedOutput.value = result.data
  } catch (e) {
    errorMessage.value = t('jsonFormat.formatError')
    errorDetail.value = e.message
    outputText.value = ''
    parsedOutput.value = null
  }
}

const handleMinify = () => {
  errorMessage.value = ''
  errorDetail.value = ''

  if (!inputText.value.trim()) {
    errorMessage.value = t('jsonFormat.emptyInput')
    outputText.value = ''
    parsedOutput.value = null
    return
  }

  const result = parseJsonDetailed(inputText.value)

  if (!result.success) {
    errorMessage.value = t('jsonFormat.invalidJson')

    if (result.line && result.column) {
      errorDetail.value = t('jsonFormat.errorPosition', {
        line: result.line,
        column: result.column
      }) + '\n' + t('jsonFormat.errorDetail') + ': ' + result.error
    } else {
      errorDetail.value = t('jsonFormat.errorDetail') + ': ' + result.error
    }

    outputText.value = ''
    parsedOutput.value = null
    return
  }

  try {
    unsafeIntegers.value = result.unsafeIntegers
    outputText.value = restoreProtectedIntegers(stringifyJson(result.data, { indent: 0, sortKeys: formatOptions.sortKeys, unicodeEscaped: formatOptions.escapeUnicode }), result.protectedValues)
    parsedOutput.value = result.data
  } catch (e) {
    errorMessage.value = t('jsonFormat.formatError')
    errorDetail.value = e.message
    outputText.value = ''
    parsedOutput.value = null
  }
}

const handleCopy = async () => {
  if (!outputText.value) return

  try {
    await navigator.clipboard.writeText(outputText.value)
    toast.success(t('formatter.copied'))
  } catch (e) {
    toast.error(t('formatter.copyFailed'))
  }
}

const handleClear = () => {
  lastCleared.value = inputText.value
  inputText.value = ''
  outputText.value = ''
  errorMessage.value = ''
  errorDetail.value = ''
  parsedOutput.value = null
  unsafeIntegers.value = []
}

const undoClear = () => { inputText.value = lastCleared.value; lastCleared.value = '' }
const applyOutput = () => { inputText.value = outputText.value; handleFormat() }
const swapInputOutput = () => { const old = inputText.value; inputText.value = outputText.value; outputText.value = old; handleFormat() }
const convertToXml = () => {
  const result = parseJsonDetailed(inputText.value)
  if (!result.success) return handleFormat()
  outputText.value = jsonValueToXml(result.data)
  viewMode.value = 'text'
  toast.success(t('formatter.converted'))
}
const handleKeydown = (event) => {
  if (event.ctrlKey && event.key === 'Enter') { event.preventDefault(); event.shiftKey ? handleMinify() : handleFormat() }
  if (event.ctrlKey && event.shiftKey && event.key.toLowerCase() === 'c') { event.preventDefault(); handleCopy() }
  if (event.key === 'Tab') {
    event.preventDefault()
    const el = event.target; const indent = getIndent(); const start = el.selectionStart
    inputText.value = inputText.value.slice(0, start) + indent + inputText.value.slice(el.selectionEnd)
    requestAnimationFrame(() => el.setSelectionRange(start + indent.length, start + indent.length))
  }
}
const handleDialogKeydown = (event) => {
  if (event.ctrlKey && event.key.toLowerCase() === 'f') {
    event.preventDefault()
    search.open()
  }
}

const handlePathSelect = (path) => {
  // JsonTreeView 已负责展示和复制路径；保留事件入口用于后续联动。
  return path
}
</script>

<style scoped>
.json-format-content {
  display: flex;
  flex-direction: column;
  gap: var(--spacing-md);
  padding: var(--spacing-lg-m);
  height: 100%;
  min-height: 0;
  overflow: hidden;
}

.panel-section {
  display: flex;
  flex-direction: column;
  gap: var(--spacing-sm);
  height: 100%;
  min-height: 0;
}

.section-label {
  display: flex;
  justify-content: space-between;
  align-items: center;
  font-weight: var(--font-weight-semibold);
  color: var(--text-primary);
  font-size: var(--font-size-base);
}

.output-actions {
  display: flex;
  align-items: center;
  gap: var(--spacing-md);
}

.format-options {
  display: flex;
  gap: var(--spacing-lg);
  padding: var(--spacing-sm-m) var(--spacing-lg);
  background-color: var(--hover-color);
  border-radius: var(--border-radius);
  flex-wrap: wrap;
  align-items: center;
  flex-shrink: 0;
}

.option-group {
  display: flex;
  align-items: center;
  gap: var(--spacing-sm);
}

.option-label {
  font-size: var(--font-size-base);
  color: var(--text-secondary);
  font-weight: var(--font-weight-medium);
}

.json-actions {
  display: flex;
  gap: var(--spacing-md);
  justify-content: center;
  flex-wrap: wrap;
  flex-shrink: 0;
}

.error-message {
  margin: 0;
  flex-shrink: 0;
}

.error-detail {
  margin-top: var(--spacing-sm);
  font-size: var(--font-size-md);
  line-height: var(--line-height-relaxed);
  white-space: pre-wrap;
  word-break: break-word;
  color: var(--danger-color);
}
.document-stats { color: var(--text-muted); font-size: var(--font-size-sm); text-align: right; }

.code-textarea {
  font-family: var(--font-mono);
  font-size: var(--font-size-md);
  line-height: var(--line-height-normal);
  /* 输入框自适应：撑满所在面板的剩余空间 */
  flex: 1;
  min-height: 0;
  resize: none;
}
</style>
