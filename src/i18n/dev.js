import { t as _t, getLocale, getMessages } from './index.js'

const warnedKeys = new Set()

/**
 * 开发环境翻译函数 - 带缺失翻译警告
 */
export function t(key, params) {
  const result = _t(key, params)

  if (result === key && import.meta.env?.DEV) {
    if (!warnedKeys.has(key)) {
      warnedKeys.add(key)
      const currentLocale = getLocale()
      console.warn(
        `[i18n] 缺少翻译键: "${key}" (当前语言: ${currentLocale})`,
        '\n请在 src/i18n/locales/${currentLocale}.js 中添加对应的翻译'
      )
    }
  }

  return result
}
