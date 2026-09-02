import { ref } from 'vue'

const toastProviderRef = ref(null)

export function setToastProviderRef(refValue) {
  toastProviderRef.value = refValue
}

export function useToast() {
  function addToast(options) {
    if (!toastProviderRef.value) {
      console.warn('[Toast] ToastProvider is not mounted. Please add <ToastProvider /> to your app.')
      return -1
    }
    return toastProviderRef.value.addToast(options)
  }

  function dismiss(id) {
    if (!toastProviderRef.value) return
    toastProviderRef.value.dismissToast(id)
  }

  const toast = {
    success(message, options = {}) {
      return addToast({ message, type: 'success', ...options })
    },
    warning(message, options = {}) {
      return addToast({ message, type: 'warning', ...options })
    },
    error(message, options = {}) {
      return addToast({ message, type: 'error', ...options })
    },
    info(message, options = {}) {
      return addToast({ message, type: 'info', ...options })
    },
  }

  // Also support toast({ message, type, duration }) call style
  function toastFn(options) {
    return addToast(options)
  }

  toastFn.success = toast.success
  toastFn.warning = toast.warning
  toastFn.error = toast.error
  toastFn.info = toast.info
  toastFn.dismiss = dismiss

  return toastFn
}
