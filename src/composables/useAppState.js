import { ref, computed } from 'vue'
import { invoke } from '@tauri-apps/api/core'
import { getCurrentWindow } from '@tauri-apps/api/window'
import { setLocale, t } from '../i18n'
import { handleInvokeError } from '../utils/errorHandler.js'
import { useToast } from '@/components/ui/toast'
import logger from '../utils/logger.js'
import {
  filterPhrasesByCategory,
  filterPhrasesBySearchQuery,
  normalizeIsBasicMode
} from '../utils/phraseActions.js'

const isTauri = typeof window !== 'undefined' && window.__TAURI_INTERNALS__

// 初始 settings 常量，供初始化和 resetAppState 复用
const INITIAL_SETTINGS = {
  theme_name: 'dark',
  keep_window_open: false,
  language: 'zh_CN',
  password_length: 16,
  password_uppercase: true,
  password_lowercase: true,
  password_digits: true,
  password_symbols: true,
  password_exclude_chars: '',
  hotkey: 'ctrl+alt+z',
  use_clipboard_output: true,
  window_opacity: 1.0,
  backup_path: '',
  data_path: '',
  daily_quote: '天地尚无停息，日月且有盈亏，况区区人世，能事事圆满而时时暇逸乎？只是向忙里偷闲，遇缺处知足，则操纵在我，作息自如……。\n---\n生命的每一刻都是走出旧路的新起点，就在此时此地，这一刻就是我的新起点。',
}

// 模块级状态（单例），与 usePermission.js 的模式保持一致
// 解决问题44/47：每次调用 useAppState() 不再得到独立状态
const categories = ref([])
const phrases = ref([])
const selectedCategoryId = ref('')
const searchQuery = ref('')
const defaultCategoryId = ref('')
const dynamicVariableNames = ref([])
const isLoading = ref(false)
const loadError = ref('')

const settings = ref({ ...INITIAL_SETTINGS })

const currentTheme = computed(() => settings.value.theme_name)

const currentCategoryName = computed(() => {
  if (!selectedCategoryId.value) return t('category.all')
  if (selectedCategoryId.value === 'uncategorized') return t('category.uncategorized')
  if (selectedCategoryId.value === 'favorite') return t('category.favorite')
  const category = categories.value.find(c => c.id === selectedCategoryId.value)
  return category ? category.name : t('category.all')
})

const filteredPhrases = computed(() => {
  // 解决问题53/54：复用 utils 中的过滤函数，避免重复逻辑
  let result = filterPhrasesByCategory(phrases.value, selectedCategoryId.value)
  result = filterPhrasesBySearchQuery(result, searchQuery.value)
  return result
})

// 解决问题51：逐步加载，每步独立 try/catch，避免单点失败清空已加载数据
const loadData = async () => {
  isLoading.value = true
  loadError.value = ''
  if (!isTauri) {
    categories.value = [
      { id: '1', name: '默认' },
      { id: '2', name: '工作' },
      { id: '3', name: '生活' }
    ]
    phrases.value = [
      { id: '1', name: '问候语', content: '你好，很高兴见到你！', category_id: '1', type: 'text', hidden: false },
      { id: '2', name: '邮箱', content: 'example@email.com', category_id: '2', type: 'text', hidden: false },
      { id: '3', name: '密码示例', content: '********', category_id: '3', type: 'text', hidden: true }
    ]
    selectedCategoryId.value = '1'
    isLoading.value = false
    return
  }

  // 优化启动性能：5 个无依赖的 invoke 并行执行（原串行约 5×IPC 延迟）
  const [categoriesResult, phrasesResult, settingsResult, defaultCategoryResult, variablesResult] =
    await Promise.allSettled([
      invoke('get_categories'),
      invoke('get_phrases'),
      invoke('get_settings'),
      invoke('get_default_category'),
      invoke('get_dynamic_variable_names'),
    ])

  // 1. 分类
  if (categoriesResult.status === 'fulfilled') {
    categories.value = categoriesResult.value
  } else {
    loadError.value = t('errors.loadCategoriesFailed')
    handleInvokeError(categoriesResult.reason, '加载分类', { defaultMessage: t('errors.loadCategoriesFailed') })
  }

  // 2. 短语
  if (phrasesResult.status === 'fulfilled') {
    // 归一化 is_basic_mode：配置表中可能为 null（旧数据/导入数据），
    // 加载时统一转为布尔值——仅一个内容项且无快捷键视为基础版(true)，否则为专业版(false)。
    // 推断逻辑与 PhraseEditorCard 保持一致。
    phrases.value = (phrasesResult.value || []).map(p => ({
      ...p,
      is_basic_mode: normalizeIsBasicMode(p)
    }))
  } else {
    loadError.value = t('errors.loadPhrasesFailed')
    handleInvokeError(phrasesResult.reason, '加载短语', { defaultMessage: t('errors.loadPhrasesFailed') })
  }

  if (variablesResult.status === 'fulfilled') {
    dynamicVariableNames.value = variablesResult.value || []
  } else {
    logger.error('加载动态变量元数据失败:', variablesResult.reason)
  }

  // 3. 设置
  if (settingsResult.status === 'fulfilled' && settingsResult.value) {
    const savedSettings = settingsResult.value
    settings.value = {
      theme_name: savedSettings.theme_name || 'dark',
      keep_window_open: savedSettings.keep_window_open || false,
      language: savedSettings.language || 'zh_CN',
      password_length: savedSettings.password_length || 16,
      password_uppercase: savedSettings.password_uppercase !== false,
      password_lowercase: savedSettings.password_lowercase !== false,
      password_digits: savedSettings.password_digits !== false,
      password_symbols: savedSettings.password_symbols !== false,
      password_exclude_chars: savedSettings.password_exclude_chars || '',
      hotkey: savedSettings.hotkey || 'ctrl+alt+z',
      use_clipboard_output: savedSettings.use_clipboard_output !== false,
      window_opacity: Math.max(0.3, savedSettings.window_opacity ?? 1.0),
      backup_path: savedSettings.backup_path || '',
      data_path: savedSettings.data_path || '',
      daily_quote: savedSettings.daily_quote ?? '天地尚无停息，日月且有盈亏，况区区人世，能事事圆满而时时暇逸乎？只是向忙里偷闲，遇缺处知足，则操纵在我，作息自如……。\n---\n生命的每一刻都是走出旧路的新起点，就在此时此地，这一刻就是我的新起点。',
    }
    setLocale(settings.value.language)
  } else if (settingsResult.status === 'rejected') {
    handleInvokeError(settingsResult.reason, '加载设置', { defaultMessage: t('errors.loadSettingsFailed') })
  }

  // 4. 默认分类
  if (defaultCategoryResult.status === 'fulfilled') {
    defaultCategoryId.value = defaultCategoryResult.value
  } else {
    logger.error('加载默认分类失败:', defaultCategoryResult.reason)
  }

  // 5. 自动创建默认分类（依赖第 1 步结果）
  if (categories.value.length === 0) {
    try {
      const defaultCategory = await invoke('add_category', { name: t('category.defaultName') })
      if (defaultCategory) {
        categories.value.push(defaultCategory)
      }
    } catch (error) {
      logger.error('创建默认分类失败:', error)
      useToast().error(t('errors.operationFailed'))
    }
  }

  // 6. 设置默认选中的分类（依赖第 1、4 步结果）
  if (defaultCategoryId.value) {
    selectedCategoryId.value = defaultCategoryId.value
  } else if (categories.value.length > 0 && !selectedCategoryId.value) {
    selectedCategoryId.value = ''
  }
  isLoading.value = false
}

const selectCategory = (id) => {
  selectedCategoryId.value = id
}

const selectDefaultCategory = async () => {
  if (!isTauri) return

  if (defaultCategoryId.value) {
    if (defaultCategoryId.value === '' || defaultCategoryId.value === 'uncategorized' || defaultCategoryId.value === 'favorite') {
      selectedCategoryId.value = defaultCategoryId.value
      return
    }

    const exists = categories.value.some(c => c.id === defaultCategoryId.value)
    if (exists) {
      selectedCategoryId.value = defaultCategoryId.value
    } else {
      selectedCategoryId.value = ''
      try {
        await invoke('set_default_category', { categoryId: '' })
        defaultCategoryId.value = ''
      } catch (e) {
        logger.error('清除无效默认分类失败:', e)
      }
    }
  }
}

const togglePin = async () => {
  settings.value.keep_window_open = !settings.value.keep_window_open
  if (isTauri) {
    try {
      await invoke('update_settings', {
        keepWindowOpen: settings.value.keep_window_open,
      })
    } catch (error) {
      logger.error('保存窗口常驻设置失败:', error)
      useToast().error(t('errors.operationFailed'))
    }
  }
}

const hideWindow = async () => {
  if (!isTauri) return
  try {
    const window = getCurrentWindow()
    await window.setSkipTaskbar(true)
    await window.hide()
  } catch (error) {
    logger.error('隐藏窗口失败:', error)
  }
}

// 将 HSL 字符串（如 "222 47% 11%"）转换为 rgb(r, g, b) 字符串
const hslToRgbString = (hslStr) => {
  const parts = hslStr.trim().split(/\s+/)
  if (parts.length < 3) return null
  const h = parseFloat(parts[0])
  const s = parseFloat(parts[1]) / 100
  const l = parseFloat(parts[2]) / 100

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

  r = Math.round((r + m) * 255)
  g = Math.round((g + m) * 255)
  b = Math.round((b + m) * 255)
  return `rgb(${r}, ${g}, ${b})`
}

const applyWindowOpacity = async (opacity) => {
  const alpha = Math.max(0.3, Math.min(1, opacity))

  // 每个选择器对应的主背景 CSS 变量名（直接从变量解析颜色，避免 getComputedStyle 缓存问题）
  const elementsConfig = [
    { selector: '.border-frame', varName: '--bg-color' },
    { selector: '.title-bar', varName: '--button-bg' },
    { selector: '.category-panel', varName: '--list-bg' },
    { selector: '.category-panel .panel-header', varName: '--button-bg' },
    { selector: '.phrase-panel', varName: '--list-bg' },
    { selector: '.phrase-panel .panel-header', varName: '--button-bg' },
    { selector: '.status-bar', varName: '--button-bg' },
  ]

  elementsConfig.forEach(({ selector, varName }) => {
    const elements = document.querySelectorAll(selector)
    elements.forEach(element => {
      // 清除本函数上次写入的内联背景色
      element.style.backgroundColor = ''
      // 直接读取 CSS 变量原始值，不依赖 getComputedStyle().backgroundColor
      const computedStyle = getComputedStyle(element)
      const rawVar = computedStyle.getPropertyValue(varName).trim()
      if (!rawVar) return

      let rgbStr = null
      if (rawVar.startsWith('hsl(')) {
        // 提取 hsl(...) 内部参数
        const inner = rawVar.match(/hsl\(([^)]+)\)/)
        if (inner) rgbStr = hslToRgbString(inner[1])
      } else if (rawVar.startsWith('rgb(') || rawVar.startsWith('rgba(')) {
        rgbStr = rawVar
      } else if (rawVar.startsWith('#')) {
        // hex 格式
        const hex = rawVar.slice(1)
        if (hex.length === 6) {
          const r = parseInt(hex.slice(0, 2), 16)
          const g = parseInt(hex.slice(2, 4), 16)
          const b = parseInt(hex.slice(4, 6), 16)
          rgbStr = `rgb(${r}, ${g}, ${b})`
        }
      } else {
        // 假定是 HSL 数值格式 "H S% L%"
        rgbStr = hslToRgbString(rawVar)
      }

      if (rgbStr) {
        const match = rgbStr.match(/rgba?\((\d+),\s*(\d+),\s*(\d+)/)
        if (match) {
          const r = parseInt(match[1])
          const g = parseInt(match[2])
          const b = parseInt(match[3])
          element.style.backgroundColor = `rgba(${r}, ${g}, ${b}, ${alpha})`
        }
      }
    })
  })

  if (!isTauri) return
  try {
    const window = getCurrentWindow()
    await window.setBackgroundColor({ r: 255, g: 255, b: 255, a: alpha })
  } catch (error) {
    logger.error('设置窗口透明度失败:', error)
  }
}

const handleSettingsSaved = (newSettings) => {
  const oldTheme = settings.value.theme_name
  const oldLanguage = settings.value.language
  Object.assign(settings.value, newSettings)

  return { oldTheme, oldLanguage }
}

const setDefaultCategory = async (categoryId) => {
  if (!isTauri) return
  try {
    await invoke('set_default_category', { categoryId })
    defaultCategoryId.value = categoryId
  } catch (error) {
    handleInvokeError(error, '设置默认分类', { defaultMessage: t('category.setDefaultFailed') })
  }
}

/**
 * 重置所有应用状态为初始值（M27）
 * 用于登出、切换用户或测试场景下清理单例状态
 */
export function resetAppState() {
  categories.value = []
  phrases.value = []
  selectedCategoryId.value = ''
  searchQuery.value = ''
  defaultCategoryId.value = ''
  dynamicVariableNames.value = []
  isLoading.value = false
  loadError.value = ''
  settings.value = { ...INITIAL_SETTINGS }
}

export function useAppState() {
  return {
    categories,
    phrases,
    selectedCategoryId,
    searchQuery,
    settings,
    currentTheme,
    currentCategoryName,
    filteredPhrases,
    isTauri,
    defaultCategoryId,
    dynamicVariableNames,
    isLoading,
    loadError,
    loadData,
    selectCategory,
    selectDefaultCategory,
    togglePin,
    hideWindow,
    applyWindowOpacity,
    handleSettingsSaved,
    setDefaultCategory,
    resetAppState,
  }
}
