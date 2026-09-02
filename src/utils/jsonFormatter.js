const STRING_TOKEN = /"(?:\\.|[^"\\])*"/g

export function findUnsafeIntegers(text) {
  const withoutStrings = text.replace(STRING_TOKEN, match => ' '.repeat(match.length))
  const matches = withoutStrings.match(/-?\d{16,}(?![\d.eE])/g) || []
  return [...new Set(matches.filter(value => {
    try { return BigInt(value) > BigInt(Number.MAX_SAFE_INTEGER) || BigInt(value) < BigInt(Number.MIN_SAFE_INTEGER) } catch { return false }
  }))]
}

export function parseJsonDetailed(text) {
  try {
    const unsafeIntegers = findUnsafeIntegers(text)
    const protectedValues = []
    let inString = false; let escaped = false; let chunk = ''; let protectedText = ''
    const flush = () => {
      protectedText += chunk.replace(/-?\d{16,}(?![\d.eE])/g, value => {
        if (!unsafeIntegers.includes(value)) return value
        const index = protectedValues.push(value) - 1
        return `"__QP_BIGINT_${index}__"`
      }); chunk = ''
    }
    for (const char of text) {
      if (inString) {
        protectedText += char
        if (escaped) escaped = false
        else if (char === '\\') escaped = true
        else if (char === '"') inString = false
      } else if (char === '"') {
        flush(); protectedText += char; inString = true
      } else chunk += char
    }
    flush()
    return { success: true, data: JSON.parse(protectedText), unsafeIntegers, protectedValues }
  } catch (error) {
    const info = { success: false, error: error.message, position: null, line: null, column: null }
    const position = error.message.match(/position\s+(\d+)/i)?.[1]
    const lineColumn = error.message.match(/line\s+(\d+).*column\s+(\d+)/i)
    if (position !== undefined) info.position = Number(position)
    if (lineColumn) {
      info.line = Number(lineColumn[1]); info.column = Number(lineColumn[2])
    } else if (info.position !== null) {
      const before = text.slice(0, info.position).split('\n')
      info.line = before.length; info.column = before.at(-1).length + 1
    }
    return info
  }
}

export function sortJsonKeys(value) {
  if (Array.isArray(value)) return value.map(sortJsonKeys)
  if (!value || typeof value !== 'object') return value
  return Object.keys(value).sort((a, b) => a.localeCompare(b)).reduce((result, key) => {
    result[key] = sortJsonKeys(value[key]); return result
  }, {})
}

export function escapeUnicode(text) {
  return [...text].map(char => {
    const code = char.codePointAt(0)
    if (code <= 0x7f) return char
    if (code <= 0xffff) return `\\u${code.toString(16).padStart(4, '0')}`
    const adjusted = code - 0x10000
    const high = 0xd800 + (adjusted >> 10)
    const low = 0xdc00 + (adjusted & 0x3ff)
    return `\\u${high.toString(16)}\\u${low.toString(16)}`
  }).join('')
}

export function stringifyJson(data, { indent = 2, sortKeys = false, unicodeEscaped = false } = {}) {
  const value = sortKeys ? sortJsonKeys(data) : data
  const output = JSON.stringify(value, null, indent)
  return unicodeEscaped ? escapeUnicode(output) : output
}

export function restoreProtectedIntegers(text, values = []) {
  return text.replace(/"__QP_BIGINT_(\d+)__"/g, (_, index) => values[Number(index)] ?? 'null')
}
