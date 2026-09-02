import { ref, readonly } from 'vue'

// 语言配置
const LOCALE_NAMES = {
  zh_CN: '简体中文',
  en_US: 'English',
  ja_JP: '日本語',
  ko_KR: '한국어',
  de_DE: 'Deutsch',
  es_ES: 'Español',
  ru_RU: 'Русский'
}

// 默认语言
const DEFAULT_LOCALE = 'zh_CN'

// 当前语言状态
const currentLocale = ref(DEFAULT_LOCALE)

// 已加载的语言缓存
const loadedMessages = {}

// 是否已初始化
let isInitialized = false

/**
 * 从嵌套对象中获取翻译值
 * @param {object} messages - 翻译对象
 * @param {string} key - 翻译键
 * @param {Record<string, unknown>} params - 替换参数
 * @returns {string|null} 翻译后的文本，未找到返回null
 */
function resolveTranslation(messages, key, params) {
  if (!messages) return null

  const keys = key.split('.')
  let value = messages

  for (const k of keys) {
    if (value && typeof value === 'object' && k in value) {
      value = value[k]
    } else {
      return null
    }
  }

  if (typeof value !== 'string') return null

  if (params) {
    return value.replace(/\{(\w+)\}/g, (_, paramKey) => {
      return String(params[paramKey] ?? `{${paramKey}}`)
    })
  }

  return value
}

/**
 * 翻译函数 - 支持自动回退到默认语言
 * @param {string} key - 翻译键
 * @param {Record<string, unknown>} params - 可选参数
 * @returns {string} 翻译后的文本
 */
function t(key, params) {
  const currentMessages = loadedMessages[currentLocale.value]
  if (currentMessages) {
    const result = resolveTranslation(currentMessages, key, params)
    if (result !== null) return result
  }

  const defaultMessages = loadedMessages[DEFAULT_LOCALE]
  if (defaultMessages) {
    const result = resolveTranslation(defaultMessages, key, params)
    if (result !== null) return result
  }

  return key
}

/**
 * 异步加载语言文件
 * @param {string} locale - 语言代码
 * @returns {Promise<object>} 语言包对象
 */
async function loadLocale(locale) {
  if (loadedMessages[locale]) {
    return loadedMessages[locale]
  }

  let localeModule
  switch (locale) {
    case 'zh_CN':
      localeModule = await import('./locales/zh_CN.js')
      break
    case 'en_US':
      localeModule = await import('./locales/en_US.js')
      break
    case 'ja_JP':
      localeModule = await import('./locales/ja_JP.js')
      break
    case 'ko_KR':
      localeModule = await import('./locales/ko_KR.js')
      break
    case 'de_DE':
      localeModule = await import('./locales/de_DE.js')
      break
    case 'es_ES':
      localeModule = await import('./locales/es_ES.js')
      break
    case 'ru_RU':
      localeModule = await import('./locales/ru_RU.js')
      break
    default:
      throw new Error(`Unsupported locale: ${locale}`)
  }

  loadedMessages[locale] = localeModule.default
  return localeModule.default
}

/**
 * 获取语言显示名称
 * @param {string} locale - 语言代码
 * @returns {string} 语言显示名称
 */
function getLocaleName(locale) {
  return LOCALE_NAMES[locale] || locale
}

/**
 * 设置当前语言
 * @param {string} locale - 语言代码
 * @returns {Promise<void>}
 */
export async function setLocale(locale) {
  await loadLocale(locale)
  if (loadedMessages[locale]) {
    currentLocale.value = locale
  } else {
    currentLocale.value = DEFAULT_LOCALE
  }
}

/**
 * 获取当前语言
 * @returns {string} 当前语言代码
 */
export function getLocale() {
  return currentLocale.value
}

/**
 * 获取所有已加载的语言列表
 * @returns {string[]} 语言代码数组
 */
export function getAvailableLocales() {
  return Object.keys(loadedMessages)
}

/**
 * 获取所有支持的语言列表（含显示名称）
 * @returns {Array<{code: string, name: string}>}
 */
export function getSupportedLocales() {
  return Object.keys(LOCALE_NAMES).map(code => ({
    code,
    name: LOCALE_NAMES[code]
  }))
}

/**
 * 检查语言是否已加载
 * @param {string} locale - 语言代码
 * @returns {boolean}
 */
export function isLocaleLoaded(locale) {
  return !!loadedMessages[locale]
}

/**
 * 获取语言包（用于调试或完整性检查）
 * @param {string} locale - 语言代码
 * @returns {object|null}
 */
export function getMessages(locale) {
  return loadedMessages[locale] || null
}

/**
 * 检测系统语言
 * @returns {string} 最匹配的语言代码
 */
function detectSystemLocale() {
  if (typeof navigator !== 'undefined' && navigator.language) {
    const lang = navigator.language.replace('-', '_')
    if (lang in LOCALE_NAMES) return lang

    const base = lang.split('_')[0]
    const matched = Object.keys(LOCALE_NAMES).find(l => l.startsWith(base))
    if (matched) return matched
  }
  return DEFAULT_LOCALE
}

/**
 * 初始化i18n - 加载默认语言
 * @returns {Promise<void>}
 */
export async function initI18n(autoDetect = false) {
  if (isInitialized) return

  const targetLocale = autoDetect ? detectSystemLocale() : DEFAULT_LOCALE
  await loadLocale(targetLocale)
  currentLocale.value = targetLocale
  isInitialized = true
}

/**
 * 创建 i18n 实例（兼容旧版）
 * @returns {object} i18n 实例对象
 */
export function createI18n() {
  return {
    locale: readonly(currentLocale),
    t,
    setLocale,
    getLocale,
    getAvailableLocales,
    messages: loadedMessages
  }
}

/**
 * 使用 i18n（在组件中调用，兼容旧版）
 * @returns {object} i18n 实例对象
 */
export function useI18n() {
  return {
    locale: readonly(currentLocale),
    t,
    setLocale,
    getLocale: () => currentLocale.value,
    getAvailableLocales,
    messages: loadedMessages
  }
}

/**
 * 导出翻译函数（兼容旧版直接导入）
 */
export { t }
