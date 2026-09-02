<template>
  <div class="webpage-input">
    <Input
      v-model="urlValue"
      :placeholder="placeholder"
      class="url-input"
    />
  </div>
</template>

<script setup>
import { ref, watch } from 'vue'
import { Input } from '@/components/ui/input'

const props = defineProps({
  modelValue: {
    type: String,
    default: ''
  },
  placeholder: {
    type: String,
    default: ''
  }
})

const emit = defineEmits(['update:modelValue'])

const urlValue = ref('')

watch(() => props.modelValue, (newVal) => {
  urlValue.value = newVal || ''
}, { immediate: true })

watch(urlValue, () => {
  emit('update:modelValue', urlValue.value)
})
</script>

<style scoped>
.webpage-input {
  width: 100%;
  display: flex;
  align-items: stretch;
}

.url-input {
  flex: 1;
  height: 100%;
  min-height: 80px;
}
</style>
