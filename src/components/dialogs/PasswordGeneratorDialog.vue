<template>
  <FullscreenDialog
    :model-value="modelValue"
    :title="t('password.title')"
    custom-class="password-generator-dialog"
    header-title=""
    header-subtitle=""
    :show-header-actions="false"
    :show-footer="true"
    :show-cancel-button="false"
    :show-confirm-button="false"
    @update:model-value="handleClose"
  >
    <div class="password-form space-y-4">
      <div class="form-item">
        <Label>{{ t('password.length') }}</Label>
        <div class="flex items-center gap-4">
          <Slider
            class="flex-1"
            :model-value="[settings.length]"
            :min="6"
            :max="32"
            :step="1"
            @update:model-value="settings.length = $event[0]"
          />
          <span class="text-sm font-medium w-8 text-center">{{ settings.length }}</span>
        </div>
      </div>

      <div class="grid grid-cols-2 gap-4">
        <div class="form-item">
          <Label>{{ t('password.uppercase') }}</Label>
          <Switch
            :model-value="settings.uppercase"
            @update:model-value="settings.uppercase = $event"
          />
        </div>
        <div class="form-item">
          <Label>{{ t('password.lowercase') }}</Label>
          <Switch
            :model-value="settings.lowercase"
            @update:model-value="settings.lowercase = $event"
          />
        </div>
      </div>

      <div class="grid grid-cols-2 gap-4">
        <div class="form-item">
          <Label>{{ t('password.numbers') }}</Label>
          <Switch
            :model-value="settings.digits"
            @update:model-value="settings.digits = $event"
          />
        </div>
        <div class="form-item">
          <Label>{{ t('password.symbols') }}</Label>
          <Switch
            :model-value="settings.symbols"
            @update:model-value="settings.symbols = $event"
          />
        </div>
      </div>

      <div class="form-item">
        <Label>{{ t('password.includeChars') }}</Label>
        <Input
          v-model="settings.includeChars"
          :placeholder="t('password.includeCharsPlaceholder')"
        />
      </div>

      <div class="form-item">
        <Label>{{ t('password.excludeChars') }}</Label>
        <Input
          v-model="settings.excludeChars"
          :placeholder="t('password.excludeCharsPlaceholder')"
        />
      </div>
    </div>

    <Separator />

    <div class="password-result">
      <div class="flex items-center gap-2">
        <Input :model-value="passwordError || generatedPassword" readonly class="flex-1" :class="{ 'text-destructive': passwordError }" />
        <Button variant="outline" @click="copyPassword">
          <Copy class="h-4 w-4" />
          {{ t('password.copy') }}
        </Button>
      </div>
    </div>

    <template #footerRight>
      <Button @click="generatePassword">{{ t('password.regenerate') }}</Button>
      <Button variant="secondary" @click="addPasswordToPhrases">{{ t('password.addToPhrase') }}</Button>
    </template>
  </FullscreenDialog>
</template>

<script setup>
import { ref, watch, onMounted } from 'vue'
import { useI18n } from '../../i18n'
import { Copy } from 'lucide-vue-next'
import { invoke } from '@tauri-apps/api/core'
import { useToast } from '@/components/ui/toast'
import { Button } from '@/components/ui/button'
import { Input } from '@/components/ui/input'
import { Label } from '@/components/ui/label'
import { Slider } from '@/components/ui/slider'
import { Switch } from '@/components/ui/switch'
import { Separator } from '@/components/ui/separator'
import FullscreenDialog from '../common/FullscreenDialog.vue'
import { handleInvokeError } from '../../utils/errorHandler.js'
import { usePermission } from '../../composables'
import { isTauri } from '../../utils/env.js'
import { summarizeError } from '../../utils/logPrivacy.js'

const { t } = useI18n()
const toast = useToast()
const { canUsePasswordGenerator } = usePermission()

const props = defineProps({
  modelValue: {
    type: Boolean,
    default: false
  },
  selectedCategoryId: {
    type: String,
    default: ''
  }
})

const emit = defineEmits(['update:modelValue', 'add-phrase'])

const settings = ref({
  length: 16,
  uppercase: true,
  lowercase: true,
  digits: true,
  symbols: true,
  includeChars: '',
  excludeChars: ''
})

const generatedPassword = ref('')
// 用独立状态标记错误，避免用文案字符串做条件判断（文案 i18n 化后逻辑不破坏）
const passwordError = ref('')

// 使用 Web Crypto 和拒绝采样生成均匀随机整数，避免 Math.random() 的可预测性和取模偏差。
const secureRandomInt = (maxExclusive) => {
  const range = 0x100000000
  if (!Number.isSafeInteger(maxExclusive) || maxExclusive <= 0 || maxExclusive > range) {
    throw new RangeError('maxExclusive must be an integer between 1 and 2^32')
  }

  const limit = Math.floor(range / maxExclusive) * maxExclusive
  const randomValue = new Uint32Array(1)

  do {
    crypto.getRandomValues(randomValue)
  } while (randomValue[0] >= limit)

  return randomValue[0] % maxExclusive
}

const handleClose = () => {
  emit('update:modelValue', false)
}

const loadSettings = async () => {
  if (!isTauri) return
  try {
    const savedSettings = await invoke('get_settings')
    if (savedSettings) {
      settings.value.length = savedSettings.password_length || 16
      settings.value.uppercase = savedSettings.password_uppercase !== false
      settings.value.lowercase = savedSettings.password_lowercase !== false
      settings.value.digits = savedSettings.password_digits !== false
      settings.value.symbols = savedSettings.password_symbols !== false
      settings.value.excludeChars = savedSettings.password_exclude_chars || ''
    }
  } catch (error) {
    handleInvokeError(error, '加载设置', { showMessage: false })
    console.error('Failed to load settings:', summarizeError(error))
  }
}

const generatePassword = () => {
  passwordError.value = ''
  let chars = ''
  if (settings.value.uppercase) chars += 'ABCDEFGHIJKLMNOPQRSTUVWXYZ'
  if (settings.value.lowercase) chars += 'abcdefghijklmnopqrstuvwxyz'
  if (settings.value.digits) chars += '0123456789'
  if (settings.value.symbols) chars += '!@#$%^&*()_+-=[]{}|;:,.<>?'

  if (settings.value.excludeChars) {
    const excludeSet = new Set(settings.value.excludeChars.split(''))
    chars = chars.split('').filter(c => !excludeSet.has(c)).join('')
  }

  if (!chars) {
    passwordError.value = t('password.noCharTypeError')
    generatedPassword.value = ''
    return
  }

  const includeCharsList = settings.value.includeChars ? settings.value.includeChars.split('') : []
  const filteredIncludeChars = includeCharsList.filter(c => chars.includes(c))

  if (filteredIncludeChars.length > settings.value.length) {
    passwordError.value = t('password.includeCharsExceedLength')
    generatedPassword.value = ''
    return
  }

  const result = []
  for (let i = 0; i < settings.value.length - filteredIncludeChars.length; i++) {
    result.push(chars.charAt(secureRandomInt(chars.length)))
  }

  result.push(...filteredIncludeChars)

  // Fisher-Yates 洗牌，避免必选字符总是出现在固定位置。
  for (let i = result.length - 1; i > 0; i--) {
    const j = secureRandomInt(i + 1)
    ;[result[i], result[j]] = [result[j], result[i]]
  }

  generatedPassword.value = result.join('')
}

const copyPassword = async () => {
  if (generatedPassword.value && !passwordError.value) {
    try {
      await navigator.clipboard.writeText(generatedPassword.value)
      toast.success(t('password.copied'))
    } catch (err) {
      toast.error(t('phrase.copyFailed'))
    }
  }
}

const addPasswordToPhrases = async () => {
  if (!isTauri) return
  if (generatedPassword.value && !passwordError.value) {
    try {
      const phrase = await invoke('add_phrase', {
        name: t('password.generatedName'),
        content: generatedPassword.value,
        categoryIds: props.selectedCategoryId ? [props.selectedCategoryId] : [],
        hidden: false,
        phraseType: 'text',
        afterExecutePhraseId: null,
        afterExecuteDelay: null
      })
      if (phrase) {
        emit('add-phrase', phrase)
        toast.success(t('password.addToPhraseSuccess'))
        handleClose()
      } else {
        toast.error(t('password.addToPhraseFailed'))
      }
    } catch (error) {
      handleInvokeError(error, '添加密码短语')
    }
  }
}

watch(() => settings.value, generatePassword, { immediate: true, deep: true })

watch(() => props.modelValue, (newVal) => {
  if (newVal && !canUsePasswordGenerator()) {
    toast.warning(t('password.noPermission'))
    handleClose()
  }
})

onMounted(() => {
  loadSettings().then(() => {
    generatePassword()
  })
})
</script>

<style scoped>
.password-form {
  margin: var(--spacing-lg-m) auto;
  width: 96%;
  max-width: 96%;
}

.password-result {
  margin: var(--spacing-lg) 0;
}
</style>
