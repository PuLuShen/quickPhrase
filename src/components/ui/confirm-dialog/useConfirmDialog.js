import { createApp, h } from 'vue'
import {
  Dialog,
  DialogContent,
  DialogDescription,
  DialogFooter,
  DialogHeader,
  DialogTitle,
} from '@/components/ui/dialog'
import { Button } from '@/components/ui/button'
import { AlertTriangle, XCircle, Info } from 'lucide-vue-next'

const iconMap = {
  warning: AlertTriangle,
  danger: XCircle,
  info: Info,
}

const iconColorMap = {
  warning: 'toast-icon-warning',
  danger: 'toast-icon-error',
  info: 'toast-icon-info',
}

const confirmButtonVariantMap = {
  warning: 'default',
  danger: 'destructive',
  info: 'default',
}

export function useConfirmDialog() {
  function confirm(options = {}) {
    const {
      title = '确认',
      message = '确定要执行此操作吗？',
      confirmText = '确定',
      cancelText = '取消',
      type = 'warning',
    } = options

    return new Promise((resolve) => {
      const container = document.createElement('div')
      document.body.appendChild(container)

      let resolved = false

      function onConfirm() {
        if (resolved) return
        resolved = true
        cleanup()
        resolve(true)
      }

      function onCancel() {
        if (resolved) return
        resolved = true
        cleanup()
        resolve(false)
      }

      function cleanup() {
        app.unmount()
        document.body.removeChild(container)
      }

      const IconComponent = iconMap[type] || Info
      const iconColor = iconColorMap[type] || iconColorMap.info
      const confirmVariant = confirmButtonVariantMap[type] || 'default'

      const app = createApp({
        setup() {
          return () =>
            h(Dialog, { open: true, 'onUpdate:open': (val) => { if (!val) onCancel() } }, {
              default: () => [
                h(DialogContent, { hideClose: true, class: 'sm:max-w-[425px]' }, {
                  default: () => [
                    h(DialogHeader, null, {
                      default: () => [
                        h('div', { class: 'flex items-center gap-2' }, [
                          h(IconComponent, { class: `h-5 w-5 ${iconColor}` }),
                          h(DialogTitle, null, { default: () => title }),
                        ]),
                      ],
                    }),
                    h(DialogDescription, { class: 'pl-7' }, { default: () => message }),
                    h(DialogFooter, { class: 'mt-4' }, {
                      default: () => [
                        h(Button, { variant: 'outline', onClick: onCancel }, { default: () => cancelText }),
                        h(Button, { variant: confirmVariant, onClick: onConfirm }, { default: () => confirmText }),
                      ],
                    }),
                  ],
                }),
              ],
            })
        },
      })

      app.mount(container)
    })
  }

  return { confirm }
}
