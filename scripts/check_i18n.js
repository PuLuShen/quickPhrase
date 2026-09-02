/**
 * i18n 翻译完整性检查工具
 * 
 * 使用方法：
 * node scripts/check_i18n.js [target_locale]
 * 
 * 示例：
 * node scripts/check_i18n.js           # 检查所有语言
 * node scripts/check_i18n.js ja_JP     # 只检查日文
 */

import { readFileSync, readdirSync } from 'fs'
import { join, dirname } from 'path'
import { fileURLToPath } from 'url'

const __dirname = dirname(fileURLToPath(import.meta.url))
const LOCALES_DIR = join(__dirname, '..', 'src', 'i18n', 'locales')

const DEFAULT_LOCALE = 'zh_CN'

function loadLocaleFile(locale) {
  const filePath = join(LOCALES_DIR, `${locale}.js`)
  const content = readFileSync(filePath, 'utf-8')
  const exportMatch = content.match(/export default ({[\s\S]*})/s)
  if (!exportMatch) {
    throw new Error(`无法解析语言文件: ${locale}`)
  }
  
  try {
    return new Function(`return ${exportMatch[1]}`)()
  } catch (e) {
    console.error(`解析 ${locale} 失败:`, e.message)
    return null
  }
}

function getAllKeys(obj, prefix = '') {
  const keys = []
  for (const [key, value] of Object.entries(obj)) {
    const fullKey = prefix ? `${prefix}.${key}` : key
    if (typeof value === 'object' && value !== null && !Array.isArray(value)) {
      keys.push(...getAllKeys(value, fullKey))
    } else {
      keys.push(fullKey)
    }
  }
  return keys
}

function compareLocales(defaultKeys, targetLocale, targetMessages) {
  const missing = []
  const extra = []
  
  for (const key of defaultKeys) {
    const keys = key.split('.')
    let value = targetMessages
    let found = true
    
    for (const k of keys) {
      if (value && typeof value === 'object' && k in value) {
        value = value[k]
      } else {
        found = false
        break
      }
    }
    
    if (!found || typeof value !== 'string') {
      missing.push(key)
    }
  }
  
  const targetKeys = getAllKeys(targetMessages)
  for (const key of targetKeys) {
    if (!defaultKeys.includes(key)) {
      extra.push(key)
    }
  }
  
  return { missing, extra }
}

function main() {
  const targetLocale = process.argv[2]
  
  console.log('=== i18n 翻译完整性检查 ===\n')
  
  const defaultMessages = loadLocaleFile(DEFAULT_LOCALE)
  if (!defaultMessages) {
    console.error('无法加载默认语言文件')
    process.exit(1)
  }
  
  const defaultKeys = getAllKeys(defaultMessages)
  console.log(`基准语言: ${DEFAULT_LOCALE} (${defaultKeys.length} 个翻译键)\n`)
  
  const files = readdirSync(LOCALES_DIR).filter(f => f.endsWith('.js'))
  const localesToCheck = targetLocale 
    ? files.filter(f => f === `${targetLocale}.js`)
    : files.filter(f => f !== `${DEFAULT_LOCALE}.js`)
  
  if (localesToCheck.length === 0) {
    console.error(`未找到语言文件: ${targetLocale}`)
    process.exit(1)
  }
  
  for (const file of localesToCheck) {
    const locale = file.replace('.js', '')
    const messages = loadLocaleFile(locale)
    if (!messages) continue
    
    const { missing, extra } = compareLocales(defaultKeys, locale, messages)
    const totalKeys = defaultKeys.length
    const missingCount = missing.length
    const completeness = ((totalKeys - missingCount) / totalKeys * 100).toFixed(1)
    
    console.log(`\n${locale} (${messages ? '已加载' : '加载失败'})`)
    console.log(`  翻译键数: ${getAllKeys(messages).length}`)
    console.log(`  完整度: ${completeness}% (${totalKeys - missingCount}/${totalKeys})`)
    
    if (missing.length > 0) {
      console.log(`  缺失的翻译键 (${missing.length}):`)
      missing.slice(0, 10).forEach(k => console.log(`    - ${k}`))
      if (missing.length > 10) {
        console.log(`    ... 还有 ${missing.length - 10} 个`)
      }
    }
    
    if (extra.length > 0) {
      console.log(`  额外的翻译键 (${extra.length}):`)
      extra.slice(0, 5).forEach(k => console.log(`    + ${k}`))
      if (extra.length > 5) {
        console.log(`    ... 还有 ${extra.length - 5} 个`)
      }
    }
  }
}

main()
