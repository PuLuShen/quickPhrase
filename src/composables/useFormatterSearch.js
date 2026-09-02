import { computed, ref, watch } from 'vue'

export function useFormatterSearch(documents) {
  const visible = ref(false)
  const query = ref('')
  const scope = ref('both')
  const caseSensitive = ref(false)
  const wholeWord = ref(false)
  const useRegex = ref(false)
  const currentIndex = ref(-1)
  const error = ref('')

  const matches = computed(() => {
    error.value = ''
    if (!query.value) return []
    let expression
    try {
      const escaped = useRegex.value ? query.value : query.value.replace(/[.*+?^${}()|[\]\\]/g, '\\$&')
      expression = new RegExp(wholeWord.value ? `\\b(?:${escaped})\\b` : escaped, caseSensitive.value ? 'g' : 'gi')
    } catch (reason) {
      error.value = reason.message
      return []
    }
    const found = []
    for (const document of documents.value) {
      if (scope.value !== 'both' && scope.value !== document.id) continue
      expression.lastIndex = 0
      let match
      while ((match = expression.exec(document.text || '')) && found.length < 10000) {
        found.push({ document, start: match.index, end: match.index + match[0].length })
        if (!match[0].length) expression.lastIndex++
      }
    }
    return found
  })

  const locate = (index) => {
    if (!matches.value.length) {
      currentIndex.value = -1
      return
    }
    currentIndex.value = (index + matches.value.length) % matches.value.length
    const match = matches.value[currentIndex.value]
    match.document.activate?.()
    requestAnimationFrame(() => {
      const element = match.document.getElement?.()
      if (!element) return
      element.focus()
      element.setSelectionRange(match.start, match.end)
      const line = match.document.text.slice(0, match.start).split('\n').length - 1
      element.scrollTop = Math.max(0, line * 20 - element.clientHeight / 2)
    })
  }

  const next = () => locate(currentIndex.value + 1)
  const previous = () => locate(currentIndex.value - 1)
  const open = () => { visible.value = true }
  const close = () => { visible.value = false }

  watch([query, scope, caseSensitive, wholeWord, useRegex], () => {
    currentIndex.value = -1
    if (query.value) requestAnimationFrame(next)
  })

  return { visible, query, scope, caseSensitive, wholeWord, useRegex, matches, currentIndex, error, next, previous, open, close }
}
