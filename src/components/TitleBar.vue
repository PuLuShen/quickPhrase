<template>
  <header class="title-bar" data-tauri-drag-region>
    <div class="title-bar-left" data-tauri-drag-region>
      <span class="app-icon">📝</span>
      <span class="app-title">{{ t('app.title') }}</span>
    </div>
    <div class="title-bar-right">
      <button
        class="icon-btn tool-btn"
        @click="$emit('show-scratchpad')"
        :title="t('scratchpad.title')"
        :aria-label="t('scratchpad.title')"
      >
        <StickyNote :size="14" />
      </button>
      <button
        v-if="canUsePasswordGenerator"
        class="icon-btn tool-btn"
        @click="$emit('show-password-generator')"
        :title="t('menu.password')"
        :aria-label="t('menu.password')"
      >
        <Key :size="14" />
      </button>
      <button
        class="icon-btn tool-btn"
        @click="$emit('show-json-format')"
        :title="t('jsonFormat.title')"
        :aria-label="t('jsonFormat.title')"
      >
        <Braces :size="14" />
      </button>
      <button
        class="icon-btn tool-btn"
        @click="$emit('show-xml-format')"
        :title="t('xmlFormat.title')"
        :aria-label="t('xmlFormat.title')"
      >
        <FileType :size="14" />
      </button>
      <button
        class="icon-btn tool-btn"
        @click="$emit('show-translate')"
        :title="t('menu.translate')"
        :aria-label="t('menu.translate')"
      >
        <Languages :size="14" />
      </button>
      <button
        class="icon-btn tool-btn"
        @click="$emit('show-text-compare')"
        :title="t('textCompare.title')"
        :aria-label="t('textCompare.title')"
      >
        <Columns2 :size="14" />
      </button>

      <div class="toolbar-divider"></div>

      <button
        class="icon-btn tool-btn"
        :disabled="isReloading"
        @click="$emit('reload-data')"
        :title="t('ux.reloadData')"
        :aria-label="t('ux.reloadData')"
      >
        <RefreshCw :size="14" :class="{ 'is-spinning': isReloading }" />
      </button>

      <button
        class="icon-btn menu-btn"
        @click="showMenu = !showMenu"
        :title="t('menu.menu')"
        :aria-label="t('menu.menu')"
        :aria-expanded="showMenu"
        aria-haspopup="menu"
      >
        <Menu :size="14" />
      </button>
      <Transition name="dropdown">
        <div v-if="showMenu" class="dropdown-menu" role="menu" @click.stop>
          <button class="menu-item" role="menuitem" @click="$emit('show-import-export'); showMenu = false">
            <Download :size="14" />
            <span>{{ t('menu.importExport') }}</span>
          </button>
          <div class="menu-divider" role="separator"></div>
          <button class="menu-item" role="menuitem" @click="$emit('show-settings'); showMenu = false">
            <Settings :size="14" />
            <span>{{ t('menu.settings') }}</span>
          </button>
          <button class="menu-item" role="menuitem" @click="$emit('show-about'); showMenu = false">
            <Info :size="14" />
            <span>{{ t('menu.about') }}</span>
          </button>
        </div>
      </Transition>

      <button
        class="icon-btn"
        :class="{ 'pinned': settings.keep_window_open }"
        @click="$emit('toggle-pin')"
        :title="settings.keep_window_open ? t('menu.unpin') : t('menu.pin')"
        :aria-label="settings.keep_window_open ? t('menu.unpin') : t('menu.pin')"
        :aria-pressed="!!settings.keep_window_open"
      >
        <Pin :size="16" :class="{ 'pinned-icon': settings.keep_window_open }" />
      </button>
      <button class="icon-btn close-btn" @click="handleClose" :title="t('menu.close')" :aria-label="t('menu.close')">
        <X :size="16" />
      </button>
    </div>
  </header>
</template>

<script setup>
import { ref, onMounted, onUnmounted } from 'vue'
import {
  Menu,
  Download,
  Key,
  Braces,
  FileType,
  Languages,
  Settings,
  Info,
  Pin,
  X,
  StickyNote,
  RefreshCw,
  Columns2
} from 'lucide-vue-next'
import { usePermission } from '../composables'
import { useI18n } from '../i18n'

const { t } = useI18n()
const { canUsePasswordGenerator } = usePermission()

const showMenu = ref(false)

// 任务4：点击菜单外部时自动关闭二级弹窗
const handleClickOutside = (e) => {
  // 如果菜单打开且点击的不是菜单按钮和菜单内容
  if (showMenu.value) {
    const menuBtn = e.target.closest('.menu-btn')
    const dropdownMenu = e.target.closest('.dropdown-menu')
    if (!menuBtn && !dropdownMenu) {
      showMenu.value = false
    }
  }
}

onMounted(() => {
  document.addEventListener('click', handleClickOutside)
})

onUnmounted(() => {
  document.removeEventListener('click', handleClickOutside)
})

defineProps({
  settings: {
    type: Object,
    required: true
  },
  isReloading: { type: Boolean, default: false }
})

const emit = defineEmits([
  'show-scratchpad',
  'show-password-generator',
  'show-json-format',
  'show-xml-format',
  'show-translate',
  'show-text-compare',
  'show-settings',
  'show-about',
  'toggle-pin',
  'close',
  'show-import-export',
  'reload-data'
])

const handleClose = () => {
  emit('close')
}
</script>

<style scoped>
.title-bar {
  height: var(--panel-header-height);
  display: flex;
  justify-content: space-between;
  align-items: center;
  padding: 0 var(--spacing-sm-m) 0 var(--spacing-sm-m);
  flex-shrink: 0;
  user-select: none;
  box-shadow: var(--shadow-sm);
  z-index: var(--z-bar);
}

.title-bar-left {
  display: flex;
  align-items: center;
  gap: var(--spacing-sm);
  min-width: 0;
  user-select: none;
}

.app-icon {
  font-size: var(--font-size-lg);
}

.app-title {
  font-size: var(--font-size-sm);
  overflow: hidden;
  text-overflow: ellipsis;
  white-space: nowrap;
}

.title-bar-right {
  display: flex;
  align-items: center;
  gap: var(--spacing-xs-m);
  flex-shrink: 0;
  position: relative;
}

/* .icon-btn 基础样式及 :hover/:active 已抽取到全局 components.css */
/* 以下仅保留 TitleBar 特有的按钮变体 */
.icon-btn.pinned {
  background-color: var(--accent-color);
  color: var(--button-bg);
  box-shadow: var(--shadow-sm);
}

.icon-btn.close-btn:hover {
  background-color: var(--danger-color);
  color: var(--button-bg);
  transform: translateY(-1px);
  box-shadow: var(--shadow-sm);
}

.icon-btn.close-btn:active {
  transform: translateY(0);
  box-shadow: none;
}

.pinned-icon {
  transform: rotate(45deg);
}

.is-spinning { animation: titlebar-spin 0.8s linear infinite; }
@keyframes titlebar-spin { to { transform: rotate(360deg); } }

.menu-btn {
  /* data-tauri-drag-region 已在父级 header 设置，按钮默认不继承拖拽 */
}

.tool-btn {
  /* 同上 */
}

.toolbar-divider {
  width: 1px;
  height: 16px;
  background-color: var(--border-color);
  margin: 0 var(--spacing-2xs);
  flex-shrink: 0;
}

.dropdown-menu {
  position: absolute;
  top: calc(100% + var(--spacing-xs));
  right: 0;
  min-width: 180px;
  background: var(--bg-color);
  border: 1px solid var(--border-color);
  border-radius: var(--border-radius-medium);
  box-shadow: var(--shadow-lg);
  padding: var(--spacing-xs) 0;
  z-index: var(--z-dropdown);
}

.menu-item {
  display: flex;
  align-items: center;
  gap: var(--spacing-sm);
  width: 100%;
  padding: var(--spacing-sm) var(--spacing-md);
  border: none;
  background: transparent;
  cursor: pointer;
  font-size: var(--font-size-md);
  color: var(--fg-color);
  transition: background-color var(--transition-fast);
  text-align: left;
}

.menu-item:hover {
  background-color: var(--hover-color);
}

.menu-item:focus-visible {
  background-color: var(--hover-color);
  outline: none;
}

.menu-item span {
  flex: 1;
}

.menu-divider {
  height: 1px;
  background-color: var(--border-color);
  margin: var(--spacing-xs) var(--spacing-sm);
}

.dropdown-enter-active,
.dropdown-leave-active {
  transition: opacity var(--transition-fast), transform var(--transition-fast);
}

.dropdown-enter-from,
.dropdown-leave-to {
  opacity: 0;
  transform: translateY(-8px);
}
</style>
