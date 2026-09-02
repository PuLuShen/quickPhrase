/**
 * 前端日志工具
 * 通过 @tauri-apps/plugin-log 将前端日志桥接到 Rust 后端日志系统
 * 所有日志会写入日志文件，方便排查问题
 */
import { trace as tauriTrace, debug as tauriDebug, info as tauriInfo, warn as tauriWarn, error as tauriError } from '@tauri-apps/plugin-log'
import isTauri from './env.js'

const SAFE_LOG_TYPES = new Set([
  'add', 'edit', 'text', 'image', 'file', 'key', 'webpage', 'application',
  'array', 'object', 'string', 'number', 'boolean', 'null', 'undefined',
  'error', 'unknown', 'none',
])

/**
 * 日志级别枚举
 */
export const LogLevel = {
  TRACE: 'trace',
  DEBUG: 'debug',
  INFO: 'info',
  WARN: 'warn',
  ERROR: 'error',
}

function summarizeArg(arg) {
  if (arg === null) return '[type=null]'
  if (arg === undefined) return '[type=undefined]'
  if (typeof arg === 'number' || typeof arg === 'boolean') return arg
  if (typeof arg === 'string') {
    if (SAFE_LOG_TYPES.has(arg) || arg === '<empty>' || arg === '<none>') return arg
    if (/^\*\*\*.{0,4}\(len=\d+\)$/u.test(arg)) return arg
    return `[type=string length=${[...arg].length}]`
  }
  if (arg instanceof Error) {
    return `[type=error message_length=${[...String(arg.message || '')].length}]`
  }
  if (Array.isArray(arg)) return `[type=array count=${arg.length}]`
  if (typeof arg === 'object') return `[type=object field_count=${Object.keys(arg).length}]`
  return `[type=${typeof arg}]`
}

/**
 * 日志只保留固定事件名称和动态参数的类型/数量/长度，避免正文、路径或对象落盘。
 */
function sanitizeArgs(args) {
  return args.map((arg, index) => {
    if (index === 0 && typeof arg === 'string') return arg
    return summarizeArg(arg)
  })
}

/**
 * 安全调用 Tauri 日志函数，捕获可能的异常避免影响业务逻辑
 */
function safeTauriLog(fn, message) {
  try {
    fn(message).catch(() => {})
  } catch {
    // 忽略 Tauri 日志调用失败
  }
}

/**
 * 前端日志记录器
 * 同时输出到浏览器控制台和 Tauri 后端日志系统
 */
export const logger = {
  trace(...args) {
    const safeArgs = sanitizeArgs(args)
    console.trace('[QuickPhrase]', ...safeArgs)
    if (isTauri) {
      safeTauriLog(tauriTrace, safeArgs.join(' '))
    }
  },

  debug(...args) {
    const safeArgs = sanitizeArgs(args)
    console.debug('[QuickPhrase]', ...safeArgs)
    if (isTauri) {
      safeTauriLog(tauriDebug, safeArgs.join(' '))
    }
  },

  info(...args) {
    const safeArgs = sanitizeArgs(args)
    console.info('[QuickPhrase]', ...safeArgs)
    if (isTauri) {
      safeTauriLog(tauriInfo, safeArgs.join(' '))
    }
  },

  warn(...args) {
    const safeArgs = sanitizeArgs(args)
    console.warn('[QuickPhrase]', ...safeArgs)
    if (isTauri) {
      safeTauriLog(tauriWarn, safeArgs.join(' '))
    }
  },

  error(...args) {
    const safeArgs = sanitizeArgs(args)
    console.error('[QuickPhrase]', ...safeArgs)
    if (isTauri) {
      safeTauriLog(tauriError, safeArgs.join(' '))
    }
  },
}

export default logger
