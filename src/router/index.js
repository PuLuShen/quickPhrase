import { createRouter, createWebHistory } from 'vue-router'

// 业务权限系统已移除：路由不再挂 meta.requiresPermission 守卫，
// 所有功能页面对所有用户开放访问。PermissionDenied 路由同步删除。

const routes = [
  {
    path: '/',
    redirect: '/password-manager'
  },
  {
    path: '/password-manager',
    name: 'PasswordManager',
    component: () => import('@/views/PasswordManager.vue')
  },
  {
    path: '/json-formatter',
    name: 'JsonFormatter',
    component: () => import('@/views/JsonFormatter.vue')
  },
  {
    path: '/xml-formatter',
    name: 'XmlFormatter',
    component: () => import('@/views/XmlFormatter.vue')
  },
  {
    path: '/translation',
    name: 'Translation',
    component: () => import('@/views/Translation.vue')
  },
  {
    path: '/batch-operations',
    name: 'BatchOperations',
    component: () => import('@/views/BatchOperations.vue')
  },
  {
    path: '/advanced-export',
    name: 'AdvancedExport',
    component: () => import('@/views/AdvancedExport.vue')
  }
]

const router = createRouter({
  history: createWebHistory(),
  routes
})

export default router
