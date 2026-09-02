<template>
  <Dialog :open="modelValue" @update:open="handleOpenChange">
    <DialogContent class="sm:max-w-[400px]" :hide-close="true">
      <DialogHeader>
        <DialogTitle class="text-center">{{ prompt }}</DialogTitle>
        <DialogDescription class="sr-only">{{ prompt }}</DialogDescription>
      </DialogHeader>
      <div class="input-dialog-content">
        <div class="dialog-header">
          <Button variant="ghost" class="back-button" @click="handleBack">
            <ArrowLeft class="h-4 w-4" />
          </Button>
        </div>
        <div class="space-y-4">
          <Input v-model="inputValue" :placeholder="defaultValue" @keyup.enter="handleConfirm" />
        </div>
      </div>
      <DialogFooter>
        <Button @click="handleConfirm">{{ t('common.confirm') }}</Button>
      </DialogFooter>
    </DialogContent>
  </Dialog>
</template>

<script setup>
import { ref, watch } from 'vue'
import { ArrowLeft } from 'lucide-vue-next'
import { Button } from '@/components/ui/button'
import { Input } from '@/components/ui/input'
import {
  Dialog,
  DialogContent,
  DialogDescription,
  DialogFooter,
  DialogHeader,
  DialogTitle,
} from '@/components/ui/dialog'
import { useI18n } from '@/i18n'

const { t } = useI18n()

const props = defineProps({
  modelValue: {
    type: Boolean,
    default: false
  },
  prompt: {
    type: String,
    default: ''
  },
  defaultValue: {
    type: String,
    default: ''
  }
})

const emit = defineEmits(['update:modelValue', 'confirm', 'cancel'])

const inputValue = ref(props.defaultValue)

watch(() => props.defaultValue, (newVal) => {
  inputValue.value = newVal
})

watch(() => props.modelValue, (newVal) => {
  if (newVal) {
    inputValue.value = props.defaultValue
  }
})

const handleOpenChange = (open) => {
  if (!open) {
    emit('update:modelValue', false)
    emit('cancel')
  }
}

const handleBack = () => {
  emit('update:modelValue', false)
  emit('cancel')
}

const handleConfirm = () => {
  emit('confirm', inputValue.value)
}
</script>

<style scoped>
.input-dialog-content {
  width: 100%;
  max-height: 400px;
  overflow-y: auto;
}

.dialog-header {
  display: flex;
  align-items: center;
  margin-bottom: var(--spacing-lg);
}

.back-button {
  padding: var(--spacing-sm);
}
</style>
