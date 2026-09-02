<template>
  <Dialog :open="modelValue" @update:open="handleOpenChange">
    <DialogContent class="sm:max-w-[400px]" :hide-close="true">
      <DialogHeader>
        <DialogTitle class="text-center">{{ isEdit ? t('category.edit') : t('category.add') }}</DialogTitle>
        <DialogDescription class="sr-only">{{ isEdit ? t('category.edit') : t('category.add') }}</DialogDescription>
      </DialogHeader>
      <div class="dialog-content">
        <div class="dialog-header">
          <Button variant="ghost" @click="handleBack" class="back-button with-text">
            <ArrowLeft class="h-4 w-4" />
            <span class="back-text">{{ t('common.back') }}</span>
          </Button>
        </div>
        <div class="space-y-4">
          <div class="form-item">
            <Label>{{ t('category.name') }}</Label>
            <Input v-model="categoryName" :placeholder="t('category.namePlaceholder')" @keyup.enter="confirm" />
          </div>
          <div v-if="showQuotaHint" class="quota-hint">
            <Info class="h-4 w-4" />
            <span>{{ t('profile.permission.remaining') }}: {{ remainingQuota }}</span>
          </div>
        </div>
      </div>
      <DialogFooter>
        <Button @click="confirm">{{ t('common.confirm') }}</Button>
      </DialogFooter>
    </DialogContent>
  </Dialog>
</template>

<script setup>
import { ref, watch, computed } from 'vue'
import { useToast } from '@/components/ui/toast'
import { ArrowLeft, Info } from 'lucide-vue-next'
import { Button } from '@/components/ui/button'
import { Input } from '@/components/ui/input'
import { Label } from '@/components/ui/label'
import {
  Dialog,
  DialogContent,
  DialogDescription,
  DialogFooter,
  DialogHeader,
  DialogTitle,
} from '@/components/ui/dialog'
import { usePermission } from '../../composables/usePermission.js'
import { useI18n } from '../../i18n'

const { t } = useI18n()
const toast = useToast()
const { canAddCategory, getCategoryLimit, hasCategoryLimit } = usePermission()

const props = defineProps({
  modelValue: {
    type: Boolean,
    default: false
  },
  isEdit: {
    type: Boolean,
    default: false
  },
  initialName: {
    type: String,
    default: ''
  },
  categoriesCount: {
    type: Number,
    default: 0
  }
})

const emit = defineEmits(['update:modelValue', 'confirm'])

const categoryName = ref(props.initialName)

// 计算剩余配额
const remainingQuota = computed(() => {
  if (!hasCategoryLimit.value) return null
  const limit = getCategoryLimit()
  return limit - props.categoriesCount
})

// 是否显示配额提示
const showQuotaHint = computed(() => {
  return !props.isEdit && hasCategoryLimit.value && remainingQuota.value !== null
})

watch(() => props.initialName, (newVal) => {
  categoryName.value = newVal
})

watch(() => props.modelValue, (newVal) => {
  if (newVal) {
    categoryName.value = props.initialName
  }
})

const handleOpenChange = (open) => {
  if (!open) {
    emit('update:modelValue', false)
  }
}

const handleBack = () => {
  emit('update:modelValue', false)
}

const confirm = () => {
  if (!categoryName.value.trim()) {
    toast.warning(t('category.nameRequired'))
    return
  }

  // 如果是新增，检查是否可以添加
  if (!props.isEdit && !canAddCategory(props.categoriesCount)) {
    toast.warning(t('profile.permission.categoryLimitReached'))
    return
  }

  emit('confirm', categoryName.value.trim())
  emit('update:modelValue', false)
}
</script>

<style scoped>
.dialog-content {
  width: 100%;
  max-height: 400px;
  overflow-y: auto;
}

.dialog-header {
  display: flex;
  align-items: center;
  margin-bottom: var(--spacing-lg);
}

/* .back-button 基础样式见全局 components.css；此处仅保留差异覆盖 */
.back-button {
  min-width: 80px;
}

.back-button:hover {
  background: var(--hover-color);
  border-color: var(--accent-color);
  color: var(--accent-color);
}

.back-text {
  font-weight: var(--font-weight-medium);
}

/* .quota-hint 基础样式见全局 components.css；无差异覆盖 */
</style>
