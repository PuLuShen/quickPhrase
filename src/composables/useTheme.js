import { ref, watch, nextTick } from 'vue'
import { setLocale } from '../i18n'

export function useTheme(settings, applyWindowOpacity) {
  const themeRefreshKey = ref(0)

  const refreshTheme = async () => {
    themeRefreshKey.value++

    const currentTheme = settings.value.theme_name || 'dark'

    const htmlElement = document.documentElement
    const bodyElement = document.body
    // 主题清理列表须与实际保留的主题一致（dark/forest/twilight/deepsea）
    const themeClasses = ['theme-dark', 'theme-forest', 'theme-twilight', 'theme-deepsea']
    htmlElement.classList.remove(...themeClasses)
    htmlElement.classList.add(`theme-${currentTheme}`)
    // 同步设置 body 的 theme class，确保 DialogPortal 传送到 body 下的内容（如对话框、遮罩层）
    // 也能继承主题 CSS 变量
    bodyElement.classList.remove(...themeClasses)
    bodyElement.classList.add(`theme-${currentTheme}`)

    // 等待 Vue 响应式 :class 绑定（.app 的 theme-xxx）更新后再处理透明度
    await nextTick()

    // 重新应用窗口透明度：applyWindowOpacity 会先清除内联背景色、再读取新主题的
    // 计算颜色，避免旧主题 inline 颜色残留导致主题切换不生效
    if (applyWindowOpacity && settings.value.window_opacity !== undefined) {
      applyWindowOpacity(settings.value.window_opacity)
    }
  }

  const handleSettingsChange = async (newSettings) => {
    const oldLanguage = settings.value.language
    const oldOpacity = settings.value.window_opacity
    Object.assign(settings.value, newSettings)

    if (oldLanguage !== newSettings.language) {
      // t() 函数内部读取 currentLocale.value，已具备响应式
      // await setLocale 完成后，依赖 t() 的组件会自动重新渲染
      await setLocale(newSettings.language)
    }

    if (oldOpacity !== newSettings.window_opacity && applyWindowOpacity) {
      applyWindowOpacity(newSettings.window_opacity)
    }
  }

  watch(() => settings.value.theme_name, (newTheme, oldTheme) => {
    if (oldTheme && newTheme !== oldTheme) {
      refreshTheme()
    }
  })

  return {
    themeRefreshKey,
    refreshTheme,
    handleSettingsChange,
  }
}
