<template>
  <FullscreenDialog
    :model-value="modelValue"
    :title="t('xmlFormat.title')"
    custom-class="xml-format-dialog"
    :header-title="t('xmlFormat.title')"
    header-subtitle=""
    :show-header-actions="false"
    :show-window-controls="true"
    :show-footer="false"
    @update:model-value="handleClose"
  >
    <div class="xml-format-content" @keydown="handleDialogKeydown">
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
              <span>{{ t('xmlFormat.inputLabel') }}</span>
              <Button size="sm" variant="ghost" @click="search.open"><Search :size="15" /> Ctrl+F</Button>
            </div>
            <Textarea
              ref="inputRef"
              v-model="inputXml"
              :placeholder="t('xmlFormat.inputPlaceholder')"
              class="code-textarea"
              @keydown="handleKeydown"
            />
          </div>
        </template>

        <template #right>
          <div class="panel-section">
            <div class="section-label">
              <span>{{ t('xmlFormat.outputLabel') }}</span>
              <RadioGroup v-model="viewMode" class="flex items-center gap-2">
                <div class="flex items-center gap-1"><RadioGroupItem value="text" /><Label>{{ t('jsonFormat.textMode') }}</Label></div>
                <div class="flex items-center gap-1"><RadioGroupItem value="tree" /><Label>{{ t('jsonFormat.treeMode') }}</Label></div>
              </RadioGroup>
              <Button
                v-if="outputXml"
                size="sm"
                @click="copyOutput"
              >
                {{ t('xmlFormat.copy') }}
              </Button>
            </div>
            <Textarea
              v-if="viewMode === 'text'"
              ref="outputRef"
              v-model="outputXml"
              readonly
              :placeholder="t('xmlFormat.outputPlaceholder')"
              class="code-textarea"
            />
            <XmlTreeView v-else :xml="outputXml || inputXml" />
          </div>
        </template>
      </DualPanelLayout>

      <div class="format-options">
        <div class="option-group">
          <label class="option-label">{{ t('xmlFormat.indentSize') }}</label>
          <Select v-model="formatOptions.indentPreset">
            <SelectTrigger class="w-[120px]">
              <SelectValue />
            </SelectTrigger>
            <SelectContent>
              <SelectItem
                v-for="preset in INDENT_PRESETS"
                :key="preset.id"
                :value="preset.id"
              >
                {{ t(`formatter.indent.${preset.id}`) }}
              </SelectItem>
            </SelectContent>
          </Select>
        </div>

        <div class="option-group">
          <div class="flex items-center gap-2">
            <Checkbox
              :checked="formatOptions.sortAttributes"
              @update:checked="formatOptions.sortAttributes = $event"
              id="sort-attrs"
            />
            <Label for="sort-attrs" class="cursor-pointer">{{ t('xmlFormat.sortAttributes') }}</Label>
          </div>
        </div>

        <div class="option-group">
          <div class="flex items-center gap-2">
            <Checkbox
              :checked="formatOptions.useSelfClosingTags"
              @update:checked="formatOptions.useSelfClosingTags = $event"
              id="self-closing"
            />
            <Label for="self-closing" class="cursor-pointer">{{ t('xmlFormat.useSelfClosingTags') }}</Label>
          </div>
        </div>

        <div class="option-group">
          <div class="flex items-center gap-2">
            <Checkbox
              :checked="formatOptions.removeComments"
              @update:checked="formatOptions.removeComments = $event"
              id="remove-comments"
            />
            <Label for="remove-comments" class="cursor-pointer">{{ t('xmlFormat.removeComments') }}</Label>
          </div>
        </div>
        <div class="option-group flex items-center gap-2">
          <Checkbox :checked="formatOptions.preserveWhitespace" @update:checked="formatOptions.preserveWhitespace = $event" id="preserve-space" />
          <Label for="preserve-space" class="cursor-pointer">{{ t('formatter.preserveWhitespace') }}</Label>
        </div>
        <div class="option-group flex items-center gap-2">
          <Checkbox :checked="formatOptions.autoFormat" @update:checked="formatOptions.autoFormat = $event" id="auto-xml" />
          <Label for="auto-xml" class="cursor-pointer">{{ t('formatter.autoFormat') }}</Label>
        </div>
      </div>

      <div class="xml-actions">
        <Button @click="formatXml">
          {{ t('xmlFormat.format') }}
        </Button>
        <Button variant="secondary" @click="compressXml">
          {{ t('xmlFormat.compress') }}
        </Button>
        <Button variant="outline" @click="validateXml">
          {{ t('xmlFormat.validate') }}
        </Button>
        <Button variant="outline" @click="handleClear">
          {{ t('xmlFormat.clear') }}
        </Button>
        <Button v-if="lastCleared" variant="ghost" @click="undoClear">{{ t('ux.undo') }}</Button>
        <Button variant="outline" :disabled="!outputXml" @click="applyOutput">{{ t('formatter.useOutput') }}</Button>
        <Button variant="outline" :disabled="!outputXml" @click="swapInputOutput">{{ t('formatter.swap') }}</Button>
        <Button variant="outline" @click="convertToJson">{{ t('formatter.xmlToJson') }}</Button>
      </div>

      <div v-if="errorMessage" class="error-message">
        <Alert variant="destructive">
          <AlertCircle class="h-4 w-4" />
          <AlertTitle>{{ errorTitle }}</AlertTitle>
          <AlertDescription v-if="errorContext">
            <pre class="error-context">{{ errorContext }}</pre>
          </AlertDescription>
        </Alert>
      </div>

      <div v-if="validationSuccess" class="success-message">
        <Alert>
          <CheckCircle class="h-4 w-4" />
          <AlertTitle>{{ t('xmlFormat.validationSuccess') }}</AlertTitle>
          <AlertDescription>{{ t('formatter.wellFormedOnly') }}</AlertDescription>
        </Alert>
      </div>
      <div v-if="outputXml" class="document-stats">{{ t('documentStats.xml', { size: inputXml.length, elements: xmlElementCount }) }}</div>
    </div>
  </FullscreenDialog>
</template>

<script setup>
import { ref, computed, reactive, watch, onUnmounted } from 'vue'
import { AlertCircle, CheckCircle, Search } from 'lucide-vue-next'
import { useToast } from '@/components/ui/toast'
import { Button } from '@/components/ui/button'
import { Label } from '@/components/ui/label'
import { Checkbox } from '@/components/ui/checkbox'
import { Textarea } from '@/components/ui/textarea'
import { Select, SelectContent, SelectItem, SelectTrigger, SelectValue } from '@/components/ui/select'
import { RadioGroup, RadioGroupItem } from '@/components/ui/radio-group'
import { Alert, AlertTitle, AlertDescription } from '@/components/ui/alert'
import FullscreenDialog from '../common/FullscreenDialog.vue'
import DualPanelLayout from '../common/DualPanelLayout.vue'
import XmlTreeView from '../common/XmlTreeView.vue'
import FormatterSearchBar from '../common/FormatterSearchBar.vue'
import { useI18n } from '../../i18n'
import { useWindowResize } from '../../composables/useWindowResize'
import {
  formatXml as formatXmlUtil,
  compressXml as compressXmlUtil,
  validateXml as validateXmlUtil,
  INDENT_PRESETS
} from '../../utils/xmlFormatter'
import { xmlToJsonValue } from '../../utils/dataConversion'
import { useFormatterSearch } from '../../composables/useFormatterSearch'

const { t } = useI18n()
const toast = useToast()
const { enterToolMode, exitToolMode } = useWindowResize()

const props = defineProps({
  modelValue: {
    type: Boolean,
    default: false
  }
})

const emit = defineEmits(['update:modelValue'])

const inputXml = ref('')
const outputXml = ref('')
const errorMessage = ref('')
const errorTitle = ref('')
const errorContext = ref('')
const validationSuccess = ref(false)
const viewMode = ref('text')
const inputRef = ref(null)
const outputRef = ref(null)
const lastCleared = ref('')
let autoTimer = null
const searchDocuments = computed(() => [
  { id: 'input', text: inputXml.value, getElement: () => inputRef.value?.$el },
  { id: 'output', text: outputXml.value, activate: () => { viewMode.value = 'text' }, getElement: () => outputRef.value?.$el }
])
const search = useFormatterSearch(searchDocuments)

const formatOptions = reactive({
  indentPreset: 'spaces-2',
  sortAttributes: false,
  useSelfClosingTags: true,
  removeComments: false,
  preserveWhitespace: true,
  autoFormat: false
})

watch(() => props.modelValue, async (newVal) => {
  if (newVal) {
    inputXml.value ||= localStorage.getItem('quickPhrase.formatter.xmlDraft') || ''
    try { Object.assign(formatOptions, JSON.parse(localStorage.getItem('quickPhrase.formatter.xmlOptions') || '{}')) } catch { /* ignore invalid legacy settings */ }
    await enterToolMode()
  } else {
    await exitToolMode()
  }
})

watch(inputXml, value => {
  localStorage.setItem('quickPhrase.formatter.xmlDraft', value)
  if (!formatOptions.autoFormat || !value.trim()) return
  clearTimeout(autoTimer)
  autoTimer = setTimeout(formatXml, 400)
})
watch(formatOptions, value => localStorage.setItem('quickPhrase.formatter.xmlOptions', JSON.stringify(value)), { deep: true })
onUnmounted(() => clearTimeout(autoTimer))
onUnmounted(() => { exitToolMode() })

const getIndentSettings = computed(() => {
  const preset = INDENT_PRESETS.find(p => p.id === formatOptions.indentPreset)
  return preset ? preset.value : { indentSize: 2, indentChar: ' ' }
})
const xmlElementCount = computed(() => {
  if (!inputXml.value.trim()) return 0
  const doc = new DOMParser().parseFromString(inputXml.value, 'text/xml')
  return doc.querySelector('parsererror') ? 0 : doc.getElementsByTagName('*').length
})

const handleClose = async () => {
  await exitToolMode()
  emit('update:modelValue', false)
}

const clearError = () => {
  errorMessage.value = ''
  errorTitle.value = ''
  errorContext.value = ''
  validationSuccess.value = false
}

const showError = (error) => {
  errorTitle.value = error.message
  if (error.line > 0) {
    errorTitle.value += ` (${t('xmlFormat.line')} ${error.line}`
    if (error.column > 0) {
      errorTitle.value += `, ${t('xmlFormat.column')} ${error.column}`
    }
    errorTitle.value += ')'
  }

  if (error.context) {
    errorContext.value = error.context
  } else {
    errorContext.value = ''
  }

  errorMessage.value = 'error'
  if (error.line > 0) requestAnimationFrame(() => {
    const lines = inputXml.value.split('\n')
    const position = lines.slice(0, error.line - 1).reduce((sum, line) => sum + line.length + 1, 0) + Math.max(0, error.column - 1)
    const textarea = inputRef.value?.$el
    textarea?.focus(); textarea?.setSelectionRange(position, position + 1)
  })
}

const formatXml = () => {
  clearError()

  if (!inputXml.value.trim()) {
    errorTitle.value = t('xmlFormat.emptyInput')
    errorMessage.value = 'error'
    return
  }

  const indentSettings = getIndentSettings.value
  const result = formatXmlUtil(inputXml.value, {
    indentSize: indentSettings.indentSize,
    indentChar: indentSettings.indentChar,
    sortAttributes: formatOptions.sortAttributes,
    useSelfClosingTags: formatOptions.useSelfClosingTags,
    removeComments: formatOptions.removeComments,
    preserveWhitespace: formatOptions.preserveWhitespace
  })

  if (result.success) {
    outputXml.value = result.data
    toast.success(t('xmlFormat.formatSuccess'))
  } else {
    showError(result.error)
  }
}

const compressXml = () => {
  clearError()

  if (!inputXml.value.trim()) {
    errorTitle.value = t('xmlFormat.emptyInput')
    errorMessage.value = 'error'
    return
  }

  const result = compressXmlUtil(inputXml.value)

  if (result.success) {
    outputXml.value = result.data
    toast.success(t('xmlFormat.compressSuccess'))
  } else {
    showError(result.error)
  }
}

const validateXml = () => {
  clearError()

  if (!inputXml.value.trim()) {
    errorTitle.value = t('xmlFormat.emptyInput')
    errorMessage.value = 'error'
    return
  }

  const result = validateXmlUtil(inputXml.value)

  if (result.valid) {
    validationSuccess.value = true
    toast.success(t('xmlFormat.validationSuccess'))
  } else {
    showError(result.error)
  }
}

const handleClear = () => {
  lastCleared.value = inputXml.value
  inputXml.value = ''
  outputXml.value = ''
  clearError()
}

const undoClear = () => { inputXml.value = lastCleared.value; lastCleared.value = '' }
const applyOutput = () => { inputXml.value = outputXml.value; formatXml() }
const swapInputOutput = () => { const old = inputXml.value; inputXml.value = outputXml.value; outputXml.value = old; formatXml() }
const convertToJson = () => {
  clearError()
  try { outputXml.value = JSON.stringify(xmlToJsonValue(inputXml.value), null, 2); viewMode.value = 'text'; toast.success(t('formatter.converted')) }
  catch (error) { showError({ message: error.message, line: 0, column: 0, context: '' }) }
}
const handleKeydown = event => {
  if (event.ctrlKey && event.key === 'Enter') { event.preventDefault(); event.shiftKey ? compressXml() : formatXml() }
  if (event.ctrlKey && event.shiftKey && event.key.toLowerCase() === 'c') { event.preventDefault(); copyOutput() }
  if (event.key === 'Tab') {
    event.preventDefault()
    const el = event.target
    const { indentChar, indentSize } = getIndentSettings.value
    const indent = indentChar.repeat(indentSize)
    const start = el.selectionStart
    inputXml.value = inputXml.value.slice(0, start) + indent + inputXml.value.slice(el.selectionEnd)
    requestAnimationFrame(() => el.setSelectionRange(start + indent.length, start + indent.length))
  }
}
const handleDialogKeydown = event => {
  if (event.ctrlKey && event.key.toLowerCase() === 'f') {
    event.preventDefault()
    search.open()
  }
}

const copyOutput = async () => {
  if (!outputXml.value) return

  try {
    await navigator.clipboard.writeText(outputXml.value)
    toast.success(t('xmlFormat.copiedToClipboard'))
  } catch (err) {
    toast.error(t('xmlFormat.copyFailed'))
  }
}
</script>

<style scoped>
.xml-format-content {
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
  white-space: nowrap;
}

.xml-actions {
  display: flex;
  gap: var(--spacing-md);
  justify-content: center;
  flex-wrap: wrap;
  flex-shrink: 0;
}

.error-message {
  margin-top: var(--spacing-sm);
  flex-shrink: 0;
}

.error-context {
  margin-top: var(--spacing-sm);
  padding: var(--spacing-sm);
  background: var(--hover-color);
  border-radius: var(--border-radius);
  font-family: var(--font-mono);
  font-size: var(--font-size-sm);
  line-height: var(--line-height-relaxed);
  overflow-x: auto;
  white-space: pre;
}

.success-message {
  margin-top: var(--spacing-sm);
  flex-shrink: 0;
}

.code-textarea {
  font-family: var(--font-mono);
  font-size: var(--font-size-md);
  line-height: var(--line-height-normal);
  /* 输入框自适应：撑满所在面板的剩余空间 */
  flex: 1;
  min-height: 0;
  resize: none;
}
.document-stats { color: var(--text-muted); font-size: var(--font-size-sm); text-align: right; }
</style>
