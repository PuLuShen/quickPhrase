<template>
  <FullscreenDialog
    :model-value="modelValue"
    :title="t('textCompare.title')"
    :header-title="t('textCompare.title')"
    :show-header-actions="false"
    :show-window-controls="true"
    :show-footer="false"
    @update:model-value="emit('update:modelValue', $event)"
  >
    <div class="compare-page" tabindex="-1" @keydown="handleKeydown">
      <div class="compare-toolbar">
        <Button :disabled="comparing || (!leftText && !rightText)" @click="compare">
          {{ comparing ? t('textCompare.comparing') : t('textCompare.compare') }}
        </Button>
        <Button variant="outline" @click="swap"><ArrowLeftRight :size="15" />{{ t('textCompare.swap') }}</Button>
        <Button variant="outline" @click="clearAll"><Trash2 :size="15" />{{ t('textCompare.clear') }}</Button>
        <div class="toolbar-separator" />
        <div class="mode-switch" role="group" :aria-label="t('textCompare.title')">
          <button :class="{ active: compareMode === 'text' }" @click="compareMode = 'text'">{{ t('textCompare.textMode') }}</button>
          <button :class="{ active: compareMode === 'line' }" @click="compareMode = 'line'">{{ t('textCompare.lineMode') }}</button>
        </div>
        <label class="option"><Checkbox :checked="ignoreWhitespace" @update:checked="ignoreWhitespace = $event" />{{ t('textCompare.ignoreWhitespace') }}</label>
        <label class="option"><Checkbox :checked="ignoreCase" @update:checked="ignoreCase = $event" />{{ t('textCompare.ignoreCase') }}</label>
        <div class="toolbar-spacer" />
        <Button variant="ghost" size="sm" :disabled="!differenceCount" @click="goDifference(-1)"><ChevronUp :size="15" />{{ t('textCompare.previous') }}</Button>
        <span v-if="differenceCount" class="difference-position">{{ t('textCompare.differencePosition', { current: currentDifference + 1, total: differenceCount }) }}</span>
        <Button variant="ghost" size="sm" :disabled="!differenceCount" @click="goDifference(1)"><ChevronDown :size="15" />{{ t('textCompare.next') }}</Button>
      </div>

      <div class="editors">
        <section class="editor-panel">
          <div class="panel-title">{{ t('textCompare.original') }}<span>{{ lineCount(leftText) }} 行 · {{ leftText.length }} 字符</span></div>
          <Textarea v-model="leftText" class="compare-input" :placeholder="t('textCompare.originalPlaceholder')" spellcheck="false" />
        </section>
        <section class="editor-panel">
          <div class="panel-title">{{ t('textCompare.revised') }}<span>{{ lineCount(rightText) }} 行 · {{ rightText.length }} 字符</span></div>
          <Textarea v-model="rightText" class="compare-input" :placeholder="t('textCompare.revisedPlaceholder')" spellcheck="false" />
        </section>
      </div>

      <div class="result-header">
        <span v-if="hasCompared && !differenceCount" class="identical"><CheckCircle2 :size="16" />{{ t('textCompare.identical') }}</span>
        <span v-else-if="hasCompared && compareMode === 'line'">{{ t('textCompare.summary', summary) }}</span>
        <span v-else-if="hasCompared">{{ t('textCompare.textSummary', { total: differenceCount }) }}</span>
        <span v-else>{{ t('textCompare.emptyHint') }}</span>
        <span v-if="usedFastMode" class="large-hint">{{ t('textCompare.largeTextHint') }}</span>
      </div>

      <div v-if="compareMode === 'text'" ref="resultRef" class="text-diff-result">
        <section class="text-output">
          <div class="text-output-title">{{ t('textCompare.original') }}</div>
          <div class="text-content"><span v-for="(part, index) in leftSegments" :key="index" :class="[part.type, { current: part.diffId === currentDifference }]" :data-diff="part.diffId">{{ part.text }}</span></div>
        </section>
        <section class="text-output">
          <div class="text-output-title">{{ t('textCompare.revised') }}</div>
          <div class="text-content"><span v-for="(part, index) in rightSegments" :key="index" :class="[part.type, { current: part.diffId === currentDifference }]" :data-diff="part.diffId">{{ part.text }}</span></div>
        </section>
      </div>
      <div v-else ref="resultRef" class="diff-result">
        <div class="diff-heading"><span>{{ t('textCompare.originalLine') }}</span><span>{{ t('textCompare.revisedLine') }}</span></div>
        <div
          v-for="(row, index) in rows"
          :key="index"
          class="diff-row"
          :class="[`status-${row.status}`, { current: differenceRows[currentDifference] === index }]"
          :data-row="index"
        >
          <div class="diff-cell" @dblclick="copyLine(row.left)"><span class="line-number">{{ row.leftNo || '' }}</span><pre>{{ row.left }}</pre></div>
          <div class="diff-cell" @dblclick="copyLine(row.right)"><span class="line-number">{{ row.rightNo || '' }}</span><pre>{{ row.right }}</pre></div>
        </div>
      </div>
    </div>
  </FullscreenDialog>
</template>

<script setup>
import { computed, nextTick, onUnmounted, ref, watch } from 'vue'
import { ArrowLeftRight, CheckCircle2, ChevronDown, ChevronUp, Trash2 } from 'lucide-vue-next'
import FullscreenDialog from '@/components/common/FullscreenDialog.vue'
import { Button } from '@/components/ui/button'
import { Checkbox } from '@/components/ui/checkbox'
import { Textarea } from '@/components/ui/textarea'
import { useI18n } from '@/i18n'
import { useToast } from '@/components/ui/toast'
import { useWindowResize } from '@/composables/useWindowResize'

const props = defineProps({ modelValue: { type: Boolean, default: false } })
const emit = defineEmits(['update:modelValue'])
const { t } = useI18n()
const toast = useToast()
const { enterToolMode, exitToolMode } = useWindowResize()
const leftText = ref('')
const rightText = ref('')
const ignoreWhitespace = ref(false)
const ignoreCase = ref(false)
const compareMode = ref('text')
const comparing = ref(false)
const hasCompared = ref(false)
const usedFastMode = ref(false)
const rows = ref([])
const leftSegments = ref([])
const rightSegments = ref([])
const currentDifference = ref(0)
const resultRef = ref(null)

const normalize = (value) => {
  let result = value
  // “忽略空白”表示空白字符完全不参与比较，而不是将连续空白折叠成
  // 一个空格。这样 `abc`、`a b c`、Tab 和换行分隔的文本均视为一致。
  if (ignoreWhitespace.value) result = result.replace(/[\s\u3000]+/g, '')
  if (ignoreCase.value) result = result.toLocaleLowerCase()
  return result
}
const splitLines = value => value === '' ? [] : value.replace(/\r\n?/g, '\n').split('\n')
const lineCount = value => value === '' ? 0 : splitLines(value).length

const tokenize = value => value.match(/\s+|[\p{Script=Han}\p{Script=Hiragana}\p{Script=Katakana}\p{Script=Hangul}]|[\p{L}\p{N}_]+|[^\s\p{L}\p{N}_]/gu) || []

function buildOperations(left, right, complexityLimit) {
  const n = left.length
  const m = right.length
  const operations = []
  const product = n * m
  const fast = product > 30_000_000
  if (product <= complexityLimit) {
    const table = Array.from({ length: n + 1 }, () => new Uint32Array(m + 1))
    for (let i = n - 1; i >= 0; i--) {
      for (let j = m - 1; j >= 0; j--) {
        table[i][j] = normalize(left[i]) === normalize(right[j])
          ? table[i + 1][j + 1] + 1
          : Math.max(table[i + 1][j], table[i][j + 1])
      }
    }
    let i = 0
    let j = 0
    while (i < n && j < m) {
      if (normalize(left[i]) === normalize(right[j])) { operations.push({ type: 'equal', text: left[i], other: right[j] }); i++; j++ }
      else if (table[i + 1][j] >= table[i][j + 1]) operations.push({ type: 'remove', text: left[i++] })
      else operations.push({ type: 'add', text: right[j++] })
    }
    while (i < n) operations.push({ type: 'remove', text: left[i++] })
    while (j < m) operations.push({ type: 'add', text: right[j++] })
  } else if (!fast) {
    // 中等规模文本使用 Hirschberg LCS：保持精确对齐，但内存复杂度从
    // O(n*m) 降为 O(m)。这可避免 SQL 等长文本因一次插入而整段错位。
    const leftKeys = left.map(normalize)
    const rightKeys = right.map(normalize)
    const score = (aStart, aEnd, bStart, bEnd, reverse = false) => {
      const width = bEnd - bStart
      let previous = new Uint32Array(width + 1)
      let current = new Uint32Array(width + 1)
      const aLength = aEnd - aStart
      for (let ai = 0; ai < aLength; ai++) {
        current[0] = 0
        const aIndex = reverse ? aEnd - 1 - ai : aStart + ai
        for (let bj = 1; bj <= width; bj++) {
          const bIndex = reverse ? bEnd - bj : bStart + bj - 1
          current[bj] = leftKeys[aIndex] === rightKeys[bIndex]
            ? previous[bj - 1] + 1
            : Math.max(previous[bj], current[bj - 1])
        }
        const swap = previous
        previous = current
        current = swap
      }
      return previous
    }
    const matches = []
    const findMatches = (aStart, aEnd, bStart, bEnd) => {
      if (aStart >= aEnd || bStart >= bEnd) return
      if (aEnd - aStart === 1) {
        for (let j = bStart; j < bEnd; j++) {
          if (leftKeys[aStart] === rightKeys[j]) {
            matches.push([aStart, j])
            break
          }
        }
        return
      }
      const aMiddle = Math.floor((aStart + aEnd) / 2)
      const forward = score(aStart, aMiddle, bStart, bEnd)
      const backward = score(aMiddle, aEnd, bStart, bEnd, true)
      const width = bEnd - bStart
      let split = 0
      let best = -1
      for (let j = 0; j <= width; j++) {
        const value = forward[j] + backward[width - j]
        if (value > best) {
          best = value
          split = j
        }
      }
      findMatches(aStart, aMiddle, bStart, bStart + split)
      findMatches(aMiddle, aEnd, bStart + split, bEnd)
    }
    findMatches(0, n, 0, m)
    let i = 0
    let j = 0
    for (const [matchI, matchJ] of matches) {
      while (i < matchI) operations.push({ type: 'remove', text: left[i++] })
      while (j < matchJ) operations.push({ type: 'add', text: right[j++] })
      operations.push({ type: 'equal', text: left[i++], other: right[j++] })
    }
    while (i < n) operations.push({ type: 'remove', text: left[i++] })
    while (j < m) operations.push({ type: 'add', text: right[j++] })
  } else {
    const length = Math.max(n, m)
    for (let i = 0; i < length; i++) {
      if (i < n && i < m && normalize(left[i]) === normalize(right[i])) operations.push({ type: 'equal', text: left[i], other: right[i] })
      else {
        if (i < n) operations.push({ type: 'remove', text: left[i] })
        if (i < m) operations.push({ type: 'add', text: right[i] })
      }
    }
  }
  return { operations, fast }
}

function buildTextSegments(leftTextValue, rightTextValue) {
  const isWhitespaceToken = token => /^[\s\u3000]+$/u.test(token)
  // 忽略空白时必须按字符比较。若仍按单词分词，`abc` 会是一个词元，
  // `a bc` 则是两个词元；即使过滤空格，两边的词元边界仍不同。
  // 按 Unicode 字符拆分后再过滤空白，才能让空白真正不影响结果。
  const fullLeft = ignoreWhitespace.value ? Array.from(leftTextValue) : tokenize(leftTextValue)
  const fullRight = ignoreWhitespace.value ? Array.from(rightTextValue) : tokenize(rightTextValue)
  const comparedLeft = ignoreWhitespace.value ? fullLeft.filter(token => !isWhitespaceToken(token)) : fullLeft
  const comparedRight = ignoreWhitespace.value ? fullRight.filter(token => !isWhitespaceToken(token)) : fullRight
  const { operations, fast } = buildOperations(comparedLeft, comparedRight, 4_000_000)
  const left = []
  const right = []
  let leftCursor = 0
  let rightCursor = 0
  let diffId = -1
  let inDifference = false
  const flushIgnoredWhitespace = (source, cursor, target) => {
    if (!ignoreWhitespace.value) return cursor
    while (cursor < source.length && isWhitespaceToken(source[cursor])) {
      target.push({ type: 'equal', text: source[cursor], diffId: null })
      cursor++
    }
    return cursor
  }
  for (const operation of operations) {
    leftCursor = flushIgnoredWhitespace(fullLeft, leftCursor, left)
    rightCursor = flushIgnoredWhitespace(fullRight, rightCursor, right)
    if (operation.type === 'equal') {
      inDifference = false
      left.push({ type: 'equal', text: operation.text, diffId: null })
      right.push({ type: 'equal', text: operation.other, diffId: null })
      leftCursor++
      rightCursor++
    } else {
      if (!inDifference) { diffId++; inDifference = true }
      if (operation.type === 'remove') {
        left.push({ type: 'removed', text: operation.text, diffId })
        leftCursor++
      } else {
        right.push({ type: 'added', text: operation.text, diffId })
        rightCursor++
      }
    }
  }
  leftCursor = flushIgnoredWhitespace(fullLeft, leftCursor, left)
  rightCursor = flushIgnoredWhitespace(fullRight, rightCursor, right)
  return { left, right, count: diffId + 1, fast }
}

function buildRows(left, right) {
  const operationResult = buildOperations(left, right, 4_000_000)
  const operations = operationResult.operations
  usedFastMode.value = operationResult.fast

  const result = []
  let leftNo = 1
  let rightNo = 1
  for (let index = 0; index < operations.length;) {
    const operation = operations[index]
    if (operation.type === 'equal') {
      result.push({ status: 'equal', left: operation.text, right: operation.other, leftNo: leftNo++, rightNo: rightNo++ })
      index++
      continue
    }
    const removed = []
    const added = []
    while (index < operations.length && operations[index].type !== 'equal') {
      const item = operations[index++]
      if (item.type === 'remove') removed.push(item.text)
      else added.push(item.text)
    }
    const count = Math.max(removed.length, added.length)
    for (let offset = 0; offset < count; offset++) {
      const hasLeft = offset < removed.length
      const hasRight = offset < added.length
      result.push({
        status: hasLeft && hasRight ? 'changed' : hasLeft ? 'removed' : 'added',
        left: hasLeft ? removed[offset] : '',
        right: hasRight ? added[offset] : '',
        leftNo: hasLeft ? leftNo++ : null,
        rightNo: hasRight ? rightNo++ : null,
      })
    }
  }
  return result
}

const differenceRows = computed(() => rows.value.flatMap((row, index) => row.status === 'equal' ? [] : [index]))
const textDifferenceCount = ref(0)
const differenceCount = computed(() => compareMode.value === 'text' ? textDifferenceCount.value : differenceRows.value.length)
const summary = computed(() => rows.value.reduce((acc, row) => {
  if (row.status === 'added') acc.added++
  else if (row.status === 'removed') acc.removed++
  else if (row.status === 'changed') acc.changed++
  acc.total++
  return acc
}, { total: 0, added: 0, removed: 0, changed: 0 }))

const compare = async () => {
  comparing.value = true
  await nextTick()
  if (compareMode.value === 'text') {
    const result = buildTextSegments(leftText.value, rightText.value)
    leftSegments.value = result.left
    rightSegments.value = result.right
    textDifferenceCount.value = result.count
    usedFastMode.value = result.fast
  } else {
    const prepareLines = value => {
      const lines = splitLines(value)
      return ignoreWhitespace.value
        ? lines.filter(line => normalize(line) !== '')
        : lines
    }
    rows.value = buildRows(prepareLines(leftText.value), prepareLines(rightText.value))
  }
  currentDifference.value = 0
  hasCompared.value = true
  comparing.value = false
}
const swap = () => {
  const value = leftText.value
  leftText.value = rightText.value
  rightText.value = value
  if (hasCompared.value) compare()
}
const clearAll = () => {
  leftText.value = ''
  rightText.value = ''
  rows.value = []
  leftSegments.value = []
  rightSegments.value = []
  textDifferenceCount.value = 0
  hasCompared.value = false
  currentDifference.value = 0
}
const goDifference = async direction => {
  if (!differenceCount.value) return
  currentDifference.value = (currentDifference.value + direction + differenceCount.value) % differenceCount.value
  await nextTick()
  const selector = compareMode.value === 'text'
    ? `[data-diff="${currentDifference.value}"]`
    : `[data-row="${differenceRows.value[currentDifference.value]}"]`
  resultRef.value?.querySelector(selector)?.scrollIntoView({ block: 'center', behavior: 'smooth' })
}
const copyLine = async text => {
  if (!text) return
  await navigator.clipboard.writeText(text)
  toast.success(t('textCompare.copied'))
}
const handleKeydown = event => {
  if (event.ctrlKey && event.key === 'Enter') { event.preventDefault(); compare() }
  else if (event.key === 'F7') { event.preventDefault(); goDifference(event.shiftKey ? -1 : 1) }
}
watch([ignoreWhitespace, ignoreCase, compareMode], () => { if (hasCompared.value) compare() })
watch(() => props.modelValue, async open => {
  if (open) {
    await enterToolMode()
    await nextTick()
    document.querySelector('.compare-input')?.focus()
  } else {
    await exitToolMode()
  }
})
onUnmounted(() => { exitToolMode() })
</script>

<style scoped>
.compare-page { height: 100%; min-height: 0; display: grid; grid-template-rows: auto minmax(170px, 34%) auto 1fr; gap: var(--spacing-sm); padding: var(--spacing-md); outline: none; }
.compare-toolbar { display: flex; align-items: center; flex-wrap: wrap; gap: var(--spacing-sm); }
.compare-toolbar button { gap: var(--spacing-xs); }
.toolbar-separator { width: 1px; height: 24px; background: var(--border-color); }
.toolbar-spacer { flex: 1; }
.mode-switch { display: inline-flex; padding: 2px; border-radius: var(--radius-md); background: var(--bg-color-secondary); }
.mode-switch button { padding: 4px 10px; border: 0; border-radius: calc(var(--radius-md) - 2px); color: var(--text-secondary); background: transparent; cursor: pointer; }
.mode-switch button.active { color: var(--text-primary); background: var(--card-bg); box-shadow: var(--shadow-sm); }
.option { display: inline-flex; align-items: center; gap: var(--spacing-xs); cursor: pointer; font-size: 13px; }
.difference-position { color: var(--text-secondary); font-size: 12px; white-space: nowrap; }
.editors { min-height: 0; display: grid; grid-template-columns: 1fr 1fr; gap: var(--spacing-md); }
.editor-panel { min-width: 0; min-height: 0; display: flex; flex-direction: column; }
.panel-title { display: flex; justify-content: space-between; margin-bottom: var(--spacing-xs); font-weight: 600; }
.panel-title span { color: var(--text-secondary); font-size: 12px; font-weight: 400; }
.compare-input { flex: 1; min-height: 0; resize: none; font-family: var(--font-mono, Consolas, monospace); line-height: 1.55; white-space: pre; overflow: auto; }
.result-header { display: flex; align-items: center; gap: var(--spacing-md); min-height: 24px; color: var(--text-secondary); font-size: 13px; }
.identical { display: inline-flex; align-items: center; gap: var(--spacing-xs); color: var(--success-color, #22c55e); }
.large-hint { color: var(--warning-color, #f59e0b); }
.diff-result { min-height: 0; overflow: auto; border: 1px solid var(--border-color); border-radius: var(--radius-md); background: var(--background-color); font-family: var(--font-mono, Consolas, monospace); }
.text-diff-result { min-height: 0; display: grid; grid-template-columns: 1fr 1fr; overflow: hidden; border: 1px solid var(--border-color); border-radius: var(--radius-md); }
.text-output { min-width: 0; display: flex; flex-direction: column; overflow: hidden; }
.text-output + .text-output { border-left: 1px solid var(--border-color); }
.text-output-title { flex: 0 0 auto; padding: 7px 12px; border-bottom: 1px solid var(--border-color); background: var(--bg-color-secondary); font-size: 12px; font-weight: 600; }
.text-content { flex: 1; overflow: auto; padding: 12px; font-family: var(--font-mono, Consolas, monospace); line-height: 1.7; white-space: pre-wrap; overflow-wrap: anywhere; }
.text-content .removed { background: color-mix(in srgb, #ef4444 25%, transparent); text-decoration: line-through; text-decoration-color: #ef4444; }
.text-content .added { background: color-mix(in srgb, #22c55e 28%, transparent); }
.text-content [data-diff].current { outline: 2px solid var(--primary-color); }
.diff-heading, .diff-row { display: grid; grid-template-columns: 1fr 1fr; }
.diff-heading { position: sticky; top: 0; z-index: 2; background: var(--panel-header-bg, var(--background-color)); border-bottom: 1px solid var(--border-color); font: 600 12px var(--font-sans, sans-serif); }
.diff-heading span { padding: 7px 42px; }
.diff-heading span + span, .diff-cell + .diff-cell { border-left: 1px solid var(--border-color); }
.diff-row { min-height: 27px; border-bottom: 1px solid color-mix(in srgb, var(--border-color) 55%, transparent); }
.diff-row.current { outline: 2px solid var(--primary-color); outline-offset: -2px; }
.diff-cell { min-width: 0; display: grid; grid-template-columns: 40px 1fr; }
.line-number { padding: 4px 7px; text-align: right; color: var(--text-secondary); background: color-mix(in srgb, var(--border-color) 28%, transparent); user-select: none; }
.diff-cell pre { margin: 0; padding: 4px 8px; min-height: 27px; white-space: pre-wrap; overflow-wrap: anywhere; }
.status-added .diff-cell:last-child, .status-changed .diff-cell:last-child { background: color-mix(in srgb, #22c55e 17%, transparent); }
.status-removed .diff-cell:first-child, .status-changed .diff-cell:first-child { background: color-mix(in srgb, #ef4444 15%, transparent); }
@media (max-width: 760px) { .compare-page { grid-template-rows: auto minmax(230px, 42%) auto 1fr; } .editors { grid-template-columns: 1fr; } .toolbar-separator { display: none; } }
</style>
