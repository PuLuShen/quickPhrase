import { createApp } from 'vue'
import '@unocss/reset/tailwind.css'
import './styles/index.css'
import 'virtual:uno.css'
import App from './App.vue'
import pinia from './store'
import router from './router'
import logger from './utils/logger.js'
import { t, setLocale } from './i18n'

const app = createApp(App)

app.use(pinia)
app.use(router)

async function bootstrap() {
  try {
    // 确保 i18n 在应用启动前初始化，以便错误提示能够正确翻译
    try { await setLocale('zh_CN') } catch (e) { logger.error('i18n init failed:', e) }
    // 业务权限系统已移除：不再调用 initializePermissions / usePermissionStore
    app.mount('#app')
  } catch (error) {
    // M22: 不再使用 .finally() 静默挂载，捕获错误并显示错误占位 UI
    // 此处 CSS 变量尚未注入，只能使用内联样式；使用 system-ui 字体避免硬编码颜色
    logger.error('应用初始化失败:', error)
    const container = document.getElementById('app')
    if (container) {
      container.innerHTML =
        '<div style="padding:24px;font-family:system-ui,sans-serif;font-size:14px;color:#d33;">' +
        t('app.initFailed') +
        '</div>'
    }
  }
}

bootstrap()
