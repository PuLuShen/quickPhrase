#!/usr/bin/env node
/**
 * 批量替换样式中的间距魔术数字和字号魔术数字为 token。
 *
 * 用法：node scripts/replace-style-tokens.mjs
 *
 * 替换规则：
 *   1. 间距值（padding/margin/gap 的 2/4/6/8/10/12/14/16/20/24/30/32/40px）
 *      → 对应的 var(--spacing-*)
 *   2. font-size 值（10/11/12/13/14/16/20/24px）
 *      → 对应的 var(--font-size-*)
 *
 * 处理范围：所有 .vue 文件的 <style> 块、所有 .css 文件
 * 跳过：themes.css（token 定义文件）、main.js 中的内联错误 HTML
 */

import fs from 'node:fs/promises'
import path from 'node:path'
import { fileURLToPath } from 'node:url'

const __dirname = path.dirname(fileURLToPath(import.meta.url))
const ROOT = path.resolve(__dirname, '..')
const SRC_DIR = path.join(ROOT, 'src')

// 间距值 → token 映射
const SPACING_MAP = {
  '2px': 'var(--spacing-2xs)',
  '4px': 'var(--spacing-xs)',
  '6px': 'var(--spacing-xs-m)',
  '8px': 'var(--spacing-sm)',
  '10px': 'var(--spacing-sm-m)',
  '12px': 'var(--spacing-md)',
  '14px': 'var(--spacing-md-m)',
  '16px': 'var(--spacing-lg)',
  '20px': 'var(--spacing-lg-m)',
  '24px': 'var(--spacing-xl)',
  '30px': 'var(--spacing-xl-m)',
  '32px': 'var(--spacing-2xl)',
  '40px': 'var(--spacing-3xl)',
}

// 字号值 → token 映射
const FONT_SIZE_MAP = {
  '10px': 'var(--font-size-2xs)',
  '11px': 'var(--font-size-xs)',
  '12px': 'var(--font-size-sm)',
  '13px': 'var(--font-size-md)',
  '14px': 'var(--font-size-base)',
  '16px': 'var(--font-size-lg)',
  '20px': 'var(--font-size-xl)',
  '24px': 'var(--font-size-2xl)',
}

// 跳过的文件（token 定义文件本身、第三方 UI 组件）
const SKIP_FILES = new Set([
  'themes.css',
])

// 仅处理的 CSS 属性前缀（避免误伤 width/height 等尺寸值）
const SPACING_PROPS = ['padding', 'margin', 'gap', 'top', 'right', 'bottom', 'left', 'inset']

let totalSpacingReplacements = 0
let totalFontSizeReplacements = 0
let totalFilesModified = 0
const fileStats = []

/**
 * 在 <style> 块内执行替换，保留 <template> 和 <script> 不变。
 */
function processVueContent(content, filePath) {
  // 匹配 <style>...</style> 块（含 scoped 等属性）
  const styleBlockRegex = /(<style[^>]*>)([\s\S]*?)(<\/style>)/g
  let spacingCount = 0
  let fontSizeCount = 0

  const newContent = content.replace(styleBlockRegex, (match, openTag, styleContent, closeTag) => {
    const { newStyle, sc, fc } = replaceInCss(styleContent)
    spacingCount += sc
    fontSizeCount += fc
    return `${openTag}${newStyle}${closeTag}`
  })

  return { content: newContent, spacingCount, fontSizeCount }
}

/**
 * 在纯 CSS 内容中执行替换。
 * 仅替换 padding/margin/gap/inset 的值，以及 font-size 的值。
 */
function replaceInCss(cssContent) {
  let spacingCount = 0
  let fontSizeCount = 0
  let result = cssContent

  // 替换 font-size: Xpx → var(--font-size-*)
  result = result.replace(/font-size:\s*(\d+)px/g, (match, num) => {
    const key = `${num}px`
    if (FONT_SIZE_MAP[key]) {
      fontSizeCount++
      return `font-size: ${FONT_SIZE_MAP[key]}`
    }
    return match
  })

  // 替换间距属性值（支持 shorthand 和单个值）
  // padding: 10px var(--spacing-md); → padding: var(--spacing-sm-m) var(--spacing-md);
  // padding: 6px 10px; → padding: var(--spacing-xs-m) var(--spacing-sm-m);
  // margin: 2px auto 0 auto; → margin: var(--spacing-2xs) auto 0 auto;  (auto/0 不替换)
  // gap: 6px; → gap: var(--spacing-xs-m);
  const spacingPropPattern = new RegExp(
    `\\b(${SPACING_PROPS.join('|')})\\s*:\\s*([^;]+);`,
    'g'
  )

  result = result.replace(spacingPropPattern, (match, prop, valueStr) => {
    // 逐个 token 替换 valueStr 中的 Npx
    let newValue = valueStr
    for (const [px, token] of Object.entries(SPACING_MAP)) {
      // 用 \b 边界确保只替换独立的 Npx，避免 10px 误匹配 1px
      const pxPattern = new RegExp(`(?<!\\d)${px.replace('px', '')}px\\b`, 'g')
      const matches = newValue.match(pxPattern)
      if (matches) {
        spacingCount += matches.length
        newValue = newValue.replace(pxPattern, token)
      }
    }
    return `${prop}: ${newValue};`
  })

  return { newStyle: result, sc: spacingCount, fc: fontSizeCount }
}

async function walkDir(dir, ext) {
  const entries = await fs.readdir(dir, { withFileTypes: true })
  const files = []
  for (const entry of entries) {
    const fullPath = path.join(dir, entry.name)
    if (entry.isDirectory()) {
      files.push(...(await walkDir(fullPath, ext)))
    } else if (entry.name.endsWith(ext)) {
      files.push(fullPath)
    }
  }
  return files
}

async function main() {
  console.log('=== 样式 token 批量替换 ===\n')

  // 收集所有 .vue 和 .css 文件
  const vueFiles = await walkDir(SRC_DIR, '.vue')
  const cssFiles = (await walkDir(SRC_DIR, '.css')).filter(
    (f) => !SKIP_FILES.has(path.basename(f))
  )

  const allFiles = [...vueFiles, ...cssFiles]

  for (const filePath of allFiles) {
    const relPath = path.relative(ROOT, filePath)
    const content = await fs.readFile(filePath, 'utf8')
    let result

    if (filePath.endsWith('.vue')) {
      result = processVueContent(content, filePath)
    } else {
      const { newStyle, sc, fc } = replaceInCss(content)
      result = { content: newStyle, spacingCount: sc, fontSizeCount: fc }
    }

    if (result.spacingCount > 0 || result.fontSizeCount > 0) {
      await fs.writeFile(filePath, result.content, 'utf8')
      totalSpacingReplacements += result.spacingCount
      totalFontSizeReplacements += result.fontSizeCount
      totalFilesModified++
      fileStats.push({
        file: relPath,
        spacing: result.spacingCount,
        fontSize: result.fontSizeCount,
      })
      console.log(
        `  ${relPath}: 间距 ${result.spacingCount} 处, 字号 ${result.fontSizeCount} 处`
      )
    }
  }

  console.log('\n=== 汇总 ===')
  console.log(`修改文件数: ${totalFilesModified}`)
  console.log(`间距替换总数: ${totalSpacingReplacements}`)
  console.log(`字号替换总数: ${totalFontSizeReplacements}`)
  console.log(`总替换数: ${totalSpacingReplacements + totalFontSizeReplacements}`)
}

main().catch((err) => {
  console.error('替换失败:', err)
  process.exit(1)
})
