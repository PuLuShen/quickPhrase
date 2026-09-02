<template>
  <aside class="category-panel" :class="{ 'is-collapsed': isCollapsed }">
    <div class="panel-header">
      <span class="panel-title" v-show="!isCollapsed">{{ t('category.panelTitle') }}</span>
      <div class="panel-buttons">
        <button class="icon-btn icon-btn-sm" @click="handleAddClick" :title="t('category.add')" :aria-label="t('category.add')" v-show="!isCollapsed">➕</button>
        <button
          class="icon-btn icon-btn-sm collapse-btn"
          @click="toggleCollapse"
          :title="isCollapsed ? t('category.expand') : t('category.collapse')"
          :aria-label="isCollapsed ? t('category.expand') : t('category.collapse')"
          :aria-expanded="!isCollapsed"
        >
          <ChevronsRight v-if="isCollapsed" :size="16" />
          <ChevronsLeft v-else :size="16" />
        </button>
      </div>
    </div>
    <div class="category-list" v-show="!isCollapsed">
      <div
        class="category-item system-category"
        :class="{ 'is-active': selectedCategoryId === 'favorite' }"
        @click="$emit('select', 'favorite')"
      >
        <span class="category-icon">⭐</span>
        <span class="category-name">{{ t('category.favorite') }}</span>
        <span v-if="defaultCategoryId === 'favorite' && selectedCategoryId !== 'favorite'" class="default-badge" :title="t('category.defaultCategory')">⭐</span>
      </div>
      <div
        class="category-item"
        :class="{ 'is-active': selectedCategoryId === '', 'is-context-menu-target': contextMenuCategoryId === '' }"
        @click="$emit('select', '')"
        @contextmenu.prevent="$emit('context-menu', $event, { id: '', name: t('category.all') })"
      >
        <span class="category-icon">📁</span>
        <span class="category-name">{{ t('category.all') }}</span>
        <span v-if="defaultCategoryId === '' && selectedCategoryId !== ''" class="default-badge" :title="t('category.defaultCategory')">⭐</span>
      </div>
      <div
        class="category-item"
        :class="{ 'is-active': selectedCategoryId === 'uncategorized', 'is-context-menu-target': contextMenuCategoryId === 'uncategorized' }"
        @click="$emit('select', 'uncategorized')"
        @contextmenu.prevent="$emit('context-menu', $event, { id: 'uncategorized', name: t('category.uncategorized') })"
      >
        <span class="category-icon">📂</span>
        <span class="category-name">{{ t('category.uncategorized') }}</span>
        <span v-if="defaultCategoryId === 'uncategorized' && selectedCategoryId !== 'uncategorized'" class="default-badge" :title="t('category.defaultCategory')">⭐</span>
      </div>
      <div
        v-for="category in categories"
        :key="category.id"
        class="category-item"
        :class="{ 'is-active': selectedCategoryId === category.id, 'is-context-menu-target': contextMenuCategoryId === category.id }"
        @click="$emit('select', category.id)"
        @contextmenu.prevent="$emit('context-menu', $event, category)"
      >
        <span class="category-icon">📁</span>
        <span class="category-name">{{ category.name }}</span>
        <span v-if="defaultCategoryId === category.id && selectedCategoryId !== category.id" class="default-badge" :title="t('category.defaultCategory')">⭐</span>
      </div>
    </div>
  </aside>
</template>

<script setup>
import { computed } from 'vue'
import { ChevronsLeft, ChevronsRight } from 'lucide-vue-next'
import { useToast } from '@/components/ui/toast'
import { usePermission } from '../composables/usePermission.js'
import { useI18n } from '../i18n'

const { t } = useI18n()
const toast = useToast()
const { canAddCategory } = usePermission()

const props = defineProps({
  categories: {
    type: Array,
    required: true
  },
  categoriesCount: {
    type: Number,
    default: 0
  },
  selectedCategoryId: {
    type: String,
    default: ''
  },
  draggingCategoryId: {
    type: String,
    default: null
  },
  collapsed: {
    type: Boolean,
    default: false
  },
  contextMenuCategoryId: {
    type: String,
    default: null
  },
  defaultCategoryId: {
    type: String,
    default: ''
  }
})

const emit = defineEmits([
  'show-add',
  'select',
  'context-menu',
  'toggle-collapse'
])

// M18: 改用 computed 跟随 props.collapsed，避免本地状态与 prop 不同步
const isCollapsed = computed(() => props.collapsed)

const toggleCollapse = () => {
  // 通知父组件切换，由父组件通过 prop 反向控制本组件
  emit('toggle-collapse', !props.collapsed)
}

const handleAddClick = () => {
  if (!canAddCategory(props.categoriesCount)) {
    toast.warning(t('profile.permission.categoryLimitWarning'))
    return
  }
  emit('show-add')
}
</script>

<style scoped>
.category-panel {
  display: flex;
  flex-direction: column;
  border-top-left-radius: var(--border-radius);
  border-bottom-left-radius: var(--border-radius);
  overflow: hidden;
  box-shadow: var(--shadow-sm);
  z-index: var(--z-panel);
}

.category-panel.is-collapsed {
  /* 折叠态宽度由父元素 .left-panel 的 inline style 控制（见 App.vue），此处仅保留语义标识 */
}

/* .panel-header / .panel-title / .panel-buttons / .icon-btn 已抽取到全局 components.css */
/* 仅保留本组件特有的覆盖 */
.panel-header {
  padding: 0 var(--spacing-xs-m);
}

.panel-buttons {
  gap: var(--spacing-2xs);
}

.collapse-btn {
  color: var(--fg-color);
}

.category-list {
  flex: 1;
  min-height: 0;
  overflow-y: auto;
  overscroll-behavior: contain;
}

.category-item {
  height: var(--panel-header-height);
  display: flex;
  align-items: center;
  padding: 0 var(--spacing-sm-m);
  cursor: pointer;
  font-size: var(--font-size-sm);
  transition: background-color var(--transition-normal), color var(--transition-normal);
  border-radius: var(--border-radius-small);
  margin: var(--spacing-2xs) var(--spacing-xs);
  position: relative;
  overflow: hidden;
}

.category-item:hover {
  background-color: var(--hover-color);
  transform: translateX(2px);
  box-shadow: var(--shadow-sm);
}

.category-item.is-active {
  background-color: var(--accent-color);
  color: var(--button-bg);
  box-shadow: var(--shadow-sm);
  transform: translateX(2px);
}

.category-item.is-context-menu-target {
  background-color: var(--hover-color);
  box-shadow: var(--shadow-sm);
}

.system-category .category-name {
  font-weight: 600;
}

.category-icon {
  margin-right: var(--spacing-xs-m);
}

.category-name {
  overflow: hidden;
  text-overflow: ellipsis;
  white-space: nowrap;
  flex: 1;
}

.default-badge {
  margin-left: auto;
  font-size: var(--font-size-2xs);
  opacity: 0.6;
}
</style>
