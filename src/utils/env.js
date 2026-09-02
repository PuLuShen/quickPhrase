/**
 * 环境判断工具
 * 统一 isTauri 的检测方式，避免各处使用不同全局对象导致判断不一致
 *
 * Tauri v2 中全局对象为 window.__TAURI_INTERNALS__
 * 旧版 window.__TAURI__ 已废弃，仅在 v1 中使用
 */

export const isTauri =
  typeof window !== 'undefined' && !!window.__TAURI_INTERNALS__

export default isTauri
