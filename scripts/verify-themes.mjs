/**
 * 主题 WCAG 对比度验证脚本
 *
 * 解析 themes.css，提取每个主题的 HSL 变量，计算关键颜色组合的对比度。
 * 标准：
 *   - 正文（foreground vs background）：≥ 7:1 (AAA)
 *   - 次要文字（muted-foreground vs background）：≥ 4.5:1 (AA)
 *   - 按钮文字（primary vs primary-foreground）：≥ 4.5:1 (AA)
 *   - 高亮底文字（accent-soft vs accent-soft-foreground）：≥ 4.5:1 (AA)
 *   - 危险按钮（destructive vs destructive-foreground）：≥ 4.5:1 (AA)
 *   - 次级文字（secondary-text vs background）：≥ 4.5:1 (AA)
 *
 * 用法：node scripts/verify-themes.mjs
 */

import fs from 'node:fs'
import path from 'node:path'
import { fileURLToPath } from 'node:url'

const __dirname = path.dirname(fileURLToPath(import.meta.url))
const themesPath = path.resolve(__dirname, '../src/styles/themes.css')
const css = fs.readFileSync(themesPath, 'utf8')

// ---------- HSL → RGB ----------
function hslToRgb(h, s, l) {
  // h: 0-360, s/l: 0-100
  s /= 100
  l /= 100
  const c = (1 - Math.abs(2 * l - 1)) * s
  const x = c * (1 - Math.abs(((h / 60) % 2) - 1))
  const m = l - c / 2
  let r = 0, g = 0, b = 0
  if (h < 60) { r = c; g = x; b = 0 }
  else if (h < 120) { r = x; g = c; b = 0 }
  else if (h < 180) { r = 0; g = c; b = x }
  else if (h < 240) { r = 0; g = x; b = c }
  else if (h < 300) { r = x; g = 0; b = c }
  else { r = c; g = 0; b = x }
  return [
    Math.round((r + m) * 255),
    Math.round((g + m) * 255),
    Math.round((b + m) * 255)
  ]
}

// ---------- 相对亮度 ----------
function relativeLuminance([r, g, b]) {
  const toLin = (v) => {
    v /= 255
    return v <= 0.03928 ? v / 12.92 : Math.pow((v + 0.055) / 1.055, 2.4)
  }
  return 0.2126 * toLin(r) + 0.7152 * toLin(g) + 0.0722 * toLin(b)
}

// ---------- 对比度 ----------
function contrastRatio(hsl1, hsl2) {
  const l1 = relativeLuminance(hslToRgb(...hsl1))
  const l2 = relativeLuminance(hslToRgb(...hsl2))
  const lighter = Math.max(l1, l2)
  const darker = Math.min(l1, l2)
  return (lighter + 0.05) / (darker + 0.05)
}

// ---------- 解析 CSS ----------
function parseThemes(css) {
  const themes = {}
  // 匹配 .theme-xxx { ... } 块（含 :root 作为 default）
  const blockRe = /(?:^|\n)(\.theme-[\w-]+|:root)\s*\{([^}]*)\}/g
  let match
  while ((match = blockRe.exec(css)) !== null) {
    const selector = match[1].trim()
    const body = match[2]
    // :root 提供 default 主题的全部变量；.theme-default 块仅含 background:transparent，
    // 不应覆盖 :root 的变量集，故跳过 .theme-default。
    if (selector === '.theme-default') continue
    const name = selector === ':root' ? 'default' : selector.replace('.theme-', '')
    const vars = {}
    // 匹配 --var: H S L%; 或 --var: 0 0% 100%;
    const varRe = /(--[\w-]+):\s*([\d.]+)\s+([\d.]+)%?\s+([\d.]+)%\s*;/g
    let vm
    while ((vm = varRe.exec(body)) !== null) {
      const key = vm[1]
      const h = parseFloat(vm[2])
      const s = parseFloat(vm[3])
      const l = parseFloat(vm[4])
      vars[key] = [h, s, l]
    }
    themes[name] = vars
  }
  return themes
}

const themes = parseThemes(css)

// ---------- 关键对比组合 ----------
const checks = [
  { name: '正文 foreground vs background', fg: '--foreground', bg: '--background', min: 7, level: 'AAA' },
  { name: '卡片文字 card-foreground vs card', fg: '--card-foreground', bg: '--card', min: 4.5, level: 'AA' },
  { name: '次要文字 muted-foreground vs background', fg: '--muted-foreground', bg: '--background', min: 4.5, level: 'AA' },
  { name: '次级文字 secondary-text vs background', fg: '--secondary-text', bg: '--background', min: 4.5, level: 'AA' },
  { name: '按钮文字 primary vs primary-foreground', fg: '--primary', bg: '--primary-foreground', min: 4.5, level: 'AA' },
  { name: '高亮底文字 accent-soft vs accent-soft-foreground', fg: '--accent-soft-foreground', bg: '--accent-soft', min: 4.5, level: 'AA' },
  { name: '危险按钮 destructive vs destructive-foreground', fg: '--destructive', bg: '--destructive-foreground', min: 4.5, level: 'AA' },
  { name: '成功色 success vs success-foreground', fg: '--success', bg: '--success-foreground', min: 4.5, level: 'AA' },
  { name: '警告色 warning vs warning-foreground', fg: '--warning', bg: '--warning-foreground', min: 4.5, level: 'AA' },
  { name: 'popover 文字 popover-foreground vs popover', fg: '--popover-foreground', bg: '--popover', min: 4.5, level: 'AA' },
  { name: 'accent 文字 accent-foreground vs accent', fg: '--accent-foreground', bg: '--accent', min: 4.5, level: 'AA' },
  // 悬停态可读性（按钮 hover 时文字仍需可读）
  { name: '主色悬停 primary-hover vs primary-foreground', fg: '--primary-hover', bg: '--primary-foreground', min: 4.5, level: 'AA' },
  { name: '危险色悬停 destructive-hover vs destructive-foreground', fg: '--destructive-hover', bg: '--destructive-foreground', min: 4.5, level: 'AA' },
  // 表单可用性（输入框文字）
  { name: '表单输入 foreground vs input', fg: '--foreground', bg: '--input', min: 4.5, level: 'AA' },
]

// ---------- 变量完整性 ----------
const requiredVars = [
  '--background', '--foreground', '--card', '--card-foreground', '--popover', '--popover-foreground',
  '--primary', '--primary-foreground', '--secondary', '--secondary-foreground', '--muted', '--muted-foreground',
  '--accent', '--accent-foreground', '--destructive', '--destructive-foreground', '--border', '--input', '--ring',
  '--primary-hover', '--accent-soft', '--accent-soft-foreground', '--border-light', '--secondary-text',
  '--destructive-hover', '--destructive-soft', '--success', '--success-foreground', '--success-soft',
  '--warning', '--warning-foreground', '--warning-soft'
]

let allPass = true
let failCount = 0

console.log('='.repeat(80))
console.log('主题 WCAG 对比度验证报告')
console.log('='.repeat(80))

for (const [themeName, vars] of Object.entries(themes)) {
  console.log(`\n## 主题: ${themeName}`)

  // 变量完整性
  const missing = requiredVars.filter(v => !vars[v])
  if (missing.length > 0) {
    console.log(`  ⚠️  缺失变量: ${missing.join(', ')}`)
    allPass = false
    failCount++
  } else {
    console.log(`  ✓ 变量完整性: 31/31 HSL 变量齐全`)
  }

  // color-scheme（仅提示，不计入失败）
  const isDark = vars['--background'] && vars['--background'][2] < 30
  if (isDark) {
    console.log(`  ℹ️  深色主题（background L<30%），建议确认含 color-scheme: dark`)
  }

  // 对比度检查
  for (const check of checks) {
    const fg = vars[check.fg]
    const bg = vars[check.bg]
    if (!fg || !bg) {
      console.log(`  ⚠️  ${check.name}: 缺少变量 ${!fg ? check.fg : ''} ${!bg ? check.bg : ''}`)
      allPass = false
      failCount++
      continue
    }
    const ratio = contrastRatio(fg, bg)
    const pass = ratio >= check.min
    const status = pass ? '✓ PASS' : '✗ FAIL'
    console.log(`  ${status}  ${check.name}: ${ratio.toFixed(2)}:1 (需 ≥${check.min} ${check.level})`)
    if (!pass) {
      allPass = false
      failCount++
    }
  }
}

console.log('\n' + '='.repeat(80))
if (allPass) {
  console.log('✓ 全部通过：所有主题所有对比组合均达标')
} else {
  console.log(`✗ 共 ${failCount} 项未达标，需调整对应主题色值`)
}
console.log('='.repeat(80))

process.exit(allPass ? 0 : 1)
