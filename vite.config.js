import { defineConfig } from 'vite'
import vue from '@vitejs/plugin-vue'
import UnoCSS from 'unocss/vite'
import { resolve } from 'path'

// Tauri asset protocol 不返回 CORS 头，需移除 crossorigin 属性，否则 WebView2 会因 CORS 预检失败
function removeCrossoriginPlugin() {
  return {
    name: 'remove-crossorigin',
    transformIndexHtml(html) {
      return html.replace(/ crossorigin/g, '')
    }
  }
}

export default defineConfig({
  plugins: [
    UnoCSS(),
    vue(),
    removeCrossoriginPlugin(),
  ],
  resolve: {
    alias: {
      '@': resolve(import.meta.dirname, 'src')
    }
  },
  clearScreen: false,
  base: './',
  server: {
    port: 5173,
    strictPort: true,
    watch: {
      // 忽略 Rust 源码目录，避免不必要的重启
      ignored: ['**/src-tauri/**'],
    },
  },
  envPrefix: ['VITE_', 'TAURI_'],
  build: {
    // Tauri asset protocol 不返回 CORS 头，移除 crossorigin 避免加载失败
    cssCodeSplit: true,
    modulePreload: false,
    minify: 'terser',
    terserOptions: {
      compress: {
        drop_console: true,
        drop_debugger: true,
        pure_funcs: ['console.log']
      }
    },
    rollupOptions: {
      output: {
        manualChunks(id) {
          if (id.includes('/node_modules/vue/')) return 'vue-vendor'
          if (id.includes('/node_modules/reka-ui/') || id.includes('/node_modules/lucide-vue-next/')) {
            return 'ui-vendor'
          }
        }
      }
    },
    chunkSizeWarningLimit: 1000,
    assetsInlineLimit: 4096
  }
})
