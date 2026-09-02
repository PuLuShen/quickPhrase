import { ref, computed } from 'vue'

/**
 * 权限 composable 存根（stub）
 *
 * 业务功能权限系统已移除：原后端 PermissionManager / commands::permission::* 与
 * 前端 permission utils / store 均已删除。本文件保留 usePermission() 的接口签名，
 * 作为 18 个调用点的兼容垫片，避免逐个修改调用方。
 *
 * 语义：所有能力恒为「允许 / 无限制」，所有计数上限恒为 null（无限）。
 * fetchPermissions 退化为 no-op，不再发起任何 IPC 或网络请求。
 */

// 权限状态（保留响应式接口，值固定为「已授权 / 无限制」）
const permissions = ref({
  user_id: 0,
  username: '',
  permissions: [],
  roles: []
})

// 限制信息（全部恒为 true / 无限制）
const limitsInfo = ref({
  category_limit: null,
  phrase_limit: null,
  has_category_limit: false,
  has_phrase_limit: false,
  can_batch_add: true,
  can_batch_edit: true,
  can_use_password_generator: true,
  can_customize_theme: true,
  can_use_dynamic_variable: true,
  can_use_import_export: true,
  can_use_cloud_sync: true
})

/**
 * 权限拉取（存根）：不再请求后端，直接返回成功。
 * 保留 async 签名以兼容 await 调用方。
 */
async function fetchPermissions() {
  return { success: true, data: permissions.value }
}

/**
 * 清除权限（存根）：no-op，保留签名兼容登出流程调用。
 */
function clearPermissions() {
  // no-op：权限系统已移除，无需清理任何状态
}

function hasPermission() {
  return true
}

function hasAnyPermission() {
  return true
}

function hasAllPermissions() {
  return true
}

function hasRole() {
  return true
}

function isAdmin() {
  return true
}

/**
 * 获取分类数量上限（存根）：恒为 null 表示无限制。
 */
function getCategoryLimit() {
  return null
}

/**
 * 获取短语数量上限（存根）：恒为 null 表示无限制。
 */
function getPhraseLimit() {
  return null
}

function canAddCategory() {
  return true
}

function canAddPhrase() {
  return true
}

function canBatchAdd() {
  return true
}

function canBatchEdit() {
  return true
}

function canUsePasswordGenerator() {
  return true
}

function canUseDynamicVariable() {
  return true
}

function canUseImportExport() {
  return true
}

function canUseCloudSync() {
  return true
}

function canCustomizeTheme() {
  return true
}

// 计算属性（保留响应式接口）
const isLoggedIn = computed(() => permissions.value.user_id > 0)
const username = computed(() => permissions.value.username)
const userId = computed(() => permissions.value.user_id)
const hasCategoryLimit = computed(() => false)
const hasPhraseLimit = computed(() => false)

export function usePermission() {
  return {
    // 状态
    permissions,
    limitsInfo,

    // 计算属性
    isLoggedIn,
    username,
    userId,
    hasCategoryLimit,
    hasPhraseLimit,

    // 方法
    fetchPermissions,
    clearPermissions,
    hasPermission,
    hasAnyPermission,
    hasAllPermissions,
    hasRole,
    isAdmin,
    getCategoryLimit,
    getPhraseLimit,
    canAddCategory,
    canAddPhrase,
    canBatchAdd,
    canBatchEdit,
    canUsePasswordGenerator,
    canUseDynamicVariable,
    canUseImportExport,
    canUseCloudSync,
    canCustomizeTheme
  }
}
