/**
 * 间距魔术数字 → CSS 变量替换脚本
 *
 * 将 <style> 块中的 padding/margin/gap 属性里的 4/8/12/16/24px
 * 替换为 var(--spacing-xs/sm/md/lg/xl)。
 *
 * 规则：
 * - 仅替换 padding、margin、gap 属性（包括 -top/-bottom/-left/-right/-block/-inline 变体）
 * - 仅替换精确匹配 4px/8px/12px/16px/24px 的值
 * - 支持 shorthand（如 padding: 8px 16px → padding: var(--spacing-sm) var(--spacing-lg)）
 * - 不替换 0、负值、非整数 px 值
 * - 仅替换 <style> 标签内的内容，不动 <template> 和 <script>
 */
import { readFileSync, writeFileSync, readdirSync, statSync } from 'fs'
import { join, extname } from 'path'

const SPACING_MAP = {
  '4px': 'var(--spacing-xs)',
  '8px': 'var(--spacing-sm)',
  '12px': 'var(--spacing-md)',
  '16px': 'var(--spacing-lg)',
  '24px': 'var(--spacing-xl)',
}

// 匹配 padding/margin/gap 属性声明（含简写和长写）
// 例如：padding: 8px 16px;  margin-top: 4px;  gap: 12px;
const SPACING_PROP_REGEX = /((?:padding|margin|gap)(?:-(?:top|bottom|left|right|block|inline))?\s*:\s*)([^;]+)(;)/g

function replaceSpacingValues(valueStr) {
  // 按空格分割 shorthand 值，逐个替换
  return valueStr.split(/(\s+)/).map(token => {
    const trimmed = token.trim()
    // 仅替换精确匹配的 token（不含负号）
    if (SPACING_MAP[trimmed]) {
      return SPACING_MAP[trimmed]
    }
    return token // 保留空格和未匹配的值
  }).join('')
}

function processStyleContent(styleContent) {
  return styleContent.replace(SPACING_PROP_REGEX, (match, prefix, values, suffix) => {
    const newValues = replaceSpacingValues(values)
    return `${prefix}${newValues}${suffix}`
  })
}

function processVueFile(filePath) {
  const content = readFileSync(filePath, 'utf-8')

  // 提取 <style> 块并处理
  let modified = false
  const newContent = content.replace(
    /(<style[^>]*>)([\s\S]*?)(<\/style>)/g,
    (match, openTag, styleBody, closeTag) => {
      const newBody = processStyleContent(styleBody)
      if (newBody !== styleBody) {
        modified = true
      }
      return `${openTag}${newBody}${closeTag}`
    }
  )

  if (modified) {
    writeFileSync(filePath, newContent, 'utf-8')
    return true
  }
  return false
}

function processCssFile(filePath) {
  const content = readFileSync(filePath, 'utf-8')
  const newContent = processStyleContent(content)
  if (newContent !== content) {
    writeFileSync(filePath, newContent, 'utf-8')
    return true
  }
  return false
}

function walkDir(dir, ext) {
  const results = []
  for (const entry of readdirSync(dir)) {
    const fullPath = join(dir, entry)
    const stat = statSync(fullPath)
    if (stat.isDirectory()) {
      results.push(...walkDir(fullPath, ext))
    } else if (extname(fullPath) === ext) {
      results.push(fullPath)
    }
  }
  return results
}

const srcDir = 'src'
const vueFiles = walkDir(srcDir, '.vue')
const cssFiles = walkDir('src/styles', '.css')

let vueCount = 0
let cssCount = 0

for (const file of vueFiles) {
  if (processVueFile(file)) {
    vueCount++
    console.log(`  ✓ ${file}`)
  }
}

for (const file of cssFiles) {
  if (processCssFile(file)) {
    cssCount++
    console.log(`  ✓ ${file}`)
  }
}

console.log(`\n完成：修改了 ${vueCount} 个 .vue 文件和 ${cssCount} 个 .css 文件`)
