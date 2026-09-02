<template>
  <div
    v-if="visible"
    class="context-menu-overlay"
    @click="handleClose"
    @contextmenu.prevent="handleClose"
  >
    <div
      class="context-menu"
      :style="menuStyle"
      role="menu"
      @click.stop
      @keydown="handleMenuKeydown"
    >
      <div
        v-for="item in menuItems"
        :key="item.key"
        class="menu-item"
        :class="{ 'is-disabled': item.disabled, 'is-divider': item.key === 'divider' }"
        :role="item.key === 'divider' ? 'separator' : 'menuitem'"
        :tabindex="item.key === 'divider' || item.disabled ? -1 : 0"
        :aria-disabled="item.disabled || undefined"
        @click="handleItemClick(item)"
        @keydown.enter.prevent="handleItemClick(item)"
      >
        <template v-if="item.key === 'divider'">
          <div class="menu-divider"></div>
        </template>
        <template v-else>
          <component :is="item.icon" v-if="item.icon" :size="14" class="menu-item-icon" />
          <span class="menu-item-text">{{ item.label }}</span>
          <span v-if="item.shortcut" class="menu-item-shortcut">{{ item.shortcut }}</span>
        </template>
      </div>
    </div>
  </div>
</template>

<script setup>
import { computed } from 'vue'
import {
  Crosshair, Pencil, Trash2, Copy,
  FolderOpen, Image, Star, Eye, EyeOff
} from 'lucide-vue-next'
import { useI18n } from '../i18n'

const { t } = useI18n()

const props = defineProps({
  visible: {
    type: Boolean,
    default: false
  },
  position: {
    type: Object,
    default: () => ({ x: 0, y: 0 })
  },
  phrase: {
    type: Object,
    default: null
  },
  category: {
    type: Object,
    default: null
  },
  isCategory: {
    type: Boolean,
    default: false
  },
  defaultCategoryId: {
    type: String,
    default: ''
  }
})

// 问题10：在 defineEmits 中添加 'preview-image' 和 'open-file'
const emit = defineEmits([
  'close',
  'output',
  'edit',
  'delete',
  'copy',
  'toggle-hidden',
  'toggle-favorite',
  'set-default-category',
  'preview-image',
  'open-file'
])

const menuStyle = computed(() => {
  const x = Math.min(props.position.x, window.innerWidth - 200)
  const y = Math.min(props.position.y, window.innerHeight - 300)
  return {
    left: `${x}px`,
    top: `${y}px`
  }
})

const menuItems = computed(() => {
  if (props.isCategory && props.category) {
    return getCategoryMenuItems()
  } else if (props.phrase) {
    return getPhraseMenuItems()
  }
  return []
})

const getPhraseMenuItems = () => {
  const items = []
  const phrase = props.phrase
  
  items.push({
    key: 'output',
    label: t('contextMenu.output'),
    icon: Crosshair,
    shortcut: 'Enter'
  })
  
  items.push({
    key: 'copy',
    label: t('contextMenu.copyContent'),
    icon: Copy,
    shortcut: 'Ctrl+C'
  })
  
  items.push({ key: 'divider' })
  
  items.push({
    key: 'edit',
    label: t('contextMenu.edit'),
    icon: Pencil,
    shortcut: 'Ctrl+E'
  })
  
  items.push({
    key: 'delete',
    label: t('contextMenu.delete'),
    icon: Trash2,
    shortcut: 'Del'
  })

  items.push({ key: 'divider' })

  const isFavorite = (phrase.category_ids || []).includes('favorite') || phrase.category_id === 'favorite'
  items.push({
    key: 'toggle-favorite',
    label: isFavorite ? t('contextMenu.removeFavorite') : t('contextMenu.addFavorite'),
    icon: Star,
    shortcut: ''
  })

  items.push({
    key: 'toggle-hidden',
    label: phrase.hidden ? t('contextMenu.showPhrase') : t('contextMenu.hidePhrase'),
    icon: phrase.hidden ? Eye : EyeOff,
    shortcut: ''
  })

  if (phrase.type === 'image') {
    items.push({ key: 'divider' })
    items.push({
      key: 'preview-image',
      label: t('contextMenu.previewImage'),
      icon: Image,
      shortcut: ''
    })
  }
  
  if (phrase.type === 'file') {
    items.push({ key: 'divider' })
    items.push({
      key: 'open-file',
      label: t('contextMenu.openFile'),
      icon: FolderOpen,
      shortcut: ''
    })
  }
  // 注：任务5 已移除"设为默认/显示分类/上移/下移"菜单项，
  // 排序请使用 PhrasePanel 工具栏的排序按钮（PhraseSortDialog）。

  return items
}

const getCategoryMenuItems = () => {
  const items = []
  const category = props.category
  
  items.push({
    key: 'edit',
    label: t('contextMenu.editCategory'),
    icon: Pencil,
    shortcut: ''
  })
  
  items.push({
    key: 'delete',
    label: t('contextMenu.deleteCategory'),
    icon: Trash2,
    shortcut: ''
  })

  items.push({ key: 'divider' })

  const isDefault = props.defaultCategoryId === category?.id
  items.push({
    key: 'set-default-category',
    label: isDefault ? t('category.cancelDefault') : t('category.setAsDefault'),
    icon: Star,
    shortcut: ''
  })
  
  return items
}

const handleClose = () => {
  emit('close')
}

// WAI-ARIA Menu 模式：ArrowUp/ArrowDown 在可用菜单项间移动焦点
const handleMenuKeydown = (e) => {
  if (e.key !== 'ArrowDown' && e.key !== 'ArrowUp') return

  const menu = e.currentTarget
  const items = Array.from(menu.querySelectorAll('.menu-item[tabindex="0"]'))
  if (items.length === 0) return

  const currentIdx = items.indexOf(document.activeElement)
  let nextIdx

  if (e.key === 'ArrowDown') {
    nextIdx = currentIdx === -1 ? 0 : (currentIdx + 1) % items.length
  } else {
    nextIdx = currentIdx === -1 ? items.length - 1 : (currentIdx - 1 + items.length) % items.length
  }

  e.preventDefault()
  items[nextIdx]?.focus()
}

const handleItemClick = (item) => {
  if (item.key === 'divider' || item.disabled) return
  
  switch (item.key) {
    case 'output':
      emit('output', props.phrase)
      break
    case 'copy':
      emit('copy', props.phrase)
      break
    case 'edit':
      emit('edit', props.isCategory ? props.category : props.phrase)
      break
    case 'delete':
      emit('delete', props.isCategory ? props.category : props.phrase)
      break
    case 'toggle-hidden':
      emit('toggle-hidden', props.phrase)
      break
    case 'toggle-favorite':
      emit('toggle-favorite', props.phrase)
      break
    case 'set-default-category':
      emit('set-default-category', props.category)
      break
    case 'preview-image':
      // 问题10：改为 emit 事件而非只显示 toast
      emit('preview-image', props.phrase)
      break
    case 'open-file':
      // 问题10：改为 emit 'open-file' 事件（之前错误地 emit 'output'）
      emit('open-file', props.phrase)
      break
    default:
      break
  }
  
  handleClose()
}
</script>

<style scoped>
.context-menu-overlay {
  position: fixed;
  top: 0;
  left: 0;
  width: 100%;
  height: 100%;
  z-index: var(--z-overlay);
}

.context-menu {
  position: absolute;
  min-width: 180px;
  max-width: 280px;
  background: var(--bg-color);
  border: 1px solid var(--border-color);
  border-radius: var(--border-radius-medium);
  box-shadow: var(--shadow-lg);
  padding: var(--spacing-xs) 0;
  z-index: var(--z-overlay);
}

.menu-item {
  display: flex;
  align-items: center;
  gap: var(--spacing-sm);
  padding: var(--spacing-sm) var(--spacing-md);
  cursor: pointer;
  font-size: var(--font-size-md);
  color: var(--fg-color);
  transition: background-color var(--transition-fast);
}

.menu-item:hover:not(.is-disabled):not(.is-divider) {
  background-color: var(--hover-color);
}

.menu-item:focus-visible:not(.is-disabled):not(.is-divider) {
  background-color: var(--hover-color);
  outline: none;
}

.menu-item.is-disabled {
  opacity: 0.5;
  cursor: not-allowed;
}

.menu-item.is-divider {
  padding: 0;
  cursor: default;
}

.menu-divider {
  height: 1px;
  background-color: var(--border-color);
  margin: var(--spacing-xs) var(--spacing-sm);
}

.menu-item-icon {
  flex-shrink: 0;
  color: var(--text-secondary);
}

.menu-item-text {
  flex: 1;
  min-width: 0;
  overflow: hidden;
  text-overflow: ellipsis;
  white-space: nowrap;
}

.menu-item-shortcut {
  font-size: var(--font-size-xs);
  color: var(--text-secondary);
  flex-shrink: 0;
  margin-left: auto;
}
</style>
