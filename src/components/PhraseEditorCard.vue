<template>
  <div class="phrase-editor-card" :class="{ 'is-collapsed': isCollapsed }">
    <div
      class="card-header"
      role="button"
      tabindex="0"
      :aria-expanded="!isCollapsed"
      :aria-label="phraseData.name || t('phrase.nameDoubleClickPlaceholder')"
      @click="toggleCollapse"
      @keydown.enter.prevent="toggleCollapse"
      @keydown.space.prevent="toggleCollapse"
    >
      <div class="header-left">
        <div class="collapse-icon-container">
          <ChevronRight v-if="isCollapsed" :size="16" class="collapse-icon" />
          <ChevronDown v-else :size="16" class="collapse-icon" />
        </div>
        <div
          class="name-display"
          :class="{ 'is-editing': isNameEditing }"
          @dblclick.stop="startNameEditing"
          @click.stop
        >
          <template v-if="!isNameEditing">
            <span class="name-text">{{ phraseData.name || t('phrase.nameDoubleClickPlaceholder') }}</span>
          </template>
          <Input
            v-else
            ref="nameInputRef"
            v-model="phraseData.name"
            :placeholder="t('phrase.namePlaceholder')"
            class="name-input"
            @blur="finishNameEditing"
            @keyup.enter="finishNameEditing"
            @click.stop
          />
        </div>
      </div>
      <div class="header-right" @click.stop>
        <div class="mode-switch-wrapper" @click.stop>
          <span class="mode-label">{{ t('phrase.proMode') }}</span>
          <Switch :model-value="!isBasicMode" @update:model-value="isBasicMode = !$event" />
        </div>
        <TooltipProvider>
          <Tooltip>
            <TooltipTrigger as-child>
              <div class="hidden-switch-wrapper" @click.stop>
                <span class="hidden-label">{{ t('phrase.hidden') }}</span>
                <Switch :model-value="phraseData.hidden" @update:model-value="phraseData.hidden = $event" />
              </div>
            </TooltipTrigger>
            <TooltipContent side="top">{{ t('phrase.hiddenHint') }}</TooltipContent>
          </Tooltip>
        </TooltipProvider>
        <Tag :variant="getTypeTagVariant(phraseData.type)" size="sm" class="type-tag">
          {{ getTypeLabel(phraseData.type) }}
        </Tag>
        <Button
          v-if="showDelete"
          variant="destructive"
          size="icon"
          class="delete-btn"
          @click="handleDelete"
          :title="t('phrase.delete')"
          :aria-label="t('phrase.delete')"
        >
          <Trash2 :size="14" />
        </Button>
      </div>
    </div>

    <Transition name="collapse">
      <div class="card-body" v-show="!isCollapsed">
        <div class="form-section">
          <div class="form-row form-row-options" :class="{ 'no-border': isBasicMode }">
            <div class="form-group form-group-type">
              <Select v-model="phraseData.type">
                <SelectTrigger class="type-select-trigger">
                  <SelectValue :placeholder="t('phrase.selectType')" />
                </SelectTrigger>
                <SelectContent>
                  <SelectItem value="text">{{ t('phrase.text') }}</SelectItem>
                  <SelectItem value="image">{{ t('phrase.image') }}</SelectItem>
                  <SelectItem value="file">{{ t('phrase.file') }}</SelectItem>
                  <SelectItem value="key">{{ t('phrase.key') }}</SelectItem>
                  <SelectItem value="webpage">{{ t('phrase.webpage') }}</SelectItem>
                  <SelectItem value="application">{{ t('phrase.application') }}</SelectItem>
                </SelectContent>
              </Select>
            </div>
            <div class="form-group form-group-category">
              <Select
                v-model="phraseData.categoryIds"
                multiple
              >
                <SelectTrigger class="category-select-trigger">
                  <SelectValue :placeholder="t('phrase.selectCategory')" />
                </SelectTrigger>
                <SelectContent>
                  <SelectItem
                    v-for="c in categories"
                    :key="c.id"
                    :value="c.id"
                    :label="c.name"
                  >
                    {{ c.name }}
                  </SelectItem>
                </SelectContent>
              </Select>
            </div>
          </div>
          <div class="form-row" v-if="!isBasicMode">
            <div class="form-group form-group-shortcut">
              <KeyCaptureInput
                v-model="phraseData.shortcut"
                :placeholder="t('phrase.shortcutPlaceholder')"
              />
            </div>
          </div>

          <div class="form-section-content">
            <div class="content-list">
              <!-- 专业模式：使用draggable支持拖拽 -->
              <draggable
                v-if="!isBasicMode"
                v-model="phraseData.content"
                :animation="200"
                ghost-class="ghost-item"
                handle=".drag-handle"
                :item-key="(item, index) => String(index)"
                :force-fallback="true"
                group="content"
                @start="onDragStart"
                @end="onDragEnd"
              >
                <template #item="{ index }">
                  <div
                    class="content-item"
                    :class="{ 'is-default': index === phraseData.defaultOutputIndex }"
                    @mouseenter="hoveredContentIndex = index"
                    @mouseleave="hoveredContentIndex = -1"
                  >
                    <!-- 拖拽手柄：仅专业模式 -->
                    <div class="drag-handle" v-show="hoveredContentIndex === index || isDragging">
                      <GripVertical :size="12" />
                    </div>

                    <!-- 内容主体：统一 -->
                    <div class="content-main">
                      <div class="content-input">
                        <MediaInput
                          v-if="phraseData.type === 'image' || phraseData.type === 'file'"
                          v-model="phraseData.content[index].text"
                          :type="phraseData.type"
                        />
                        <KeyCaptureInput
                          v-else-if="phraseData.type === 'key'"
                          v-model="phraseData.content[index].text"
                          mode="key"
                          :placeholder="t('phrase.keyPlaceholder')"
                        />
                        <WebpageInput
                          v-else-if="phraseData.type === 'webpage'"
                          v-model="phraseData.content[index].text"
                          :placeholder="t('phrase.urlPlaceholder')"
                        />
                        <ApplicationInput
                          v-else-if="phraseData.type === 'application'"
                          v-model="phraseData.content[index].text"
                        />
                        <Textarea
                          v-else
                          v-model="phraseData.content[index].text"
                          :rows="3"
                          :placeholder="t('phrase.contentInputPlaceholder')"
                          class="content-textarea"
                          :ref="el => setTextareaRef(index, el)"
                          @focus="saveCursorPosition(index, $event)"
                          @click="saveCursorPosition(index, $event)"
                          @keyup="saveCursorPosition(index, $event)"
                        />
                      </div>

                      <!-- 执行后事件配置：仅专业模式 -->
                      <div class="content-item-footer" v-if="!isBasicMode">
                        <div
                          class="after-execute-toggle"
                          role="button"
                          tabindex="0"
                          :aria-expanded="expandedContentItems.has(index)"
                          @click="toggleContentItemExpand(index)"
                          @keydown.enter.prevent="toggleContentItemExpand(index)"
                          @keydown.space.prevent="toggleContentItemExpand(index)"
                        >
                          <ChevronRight v-if="!expandedContentItems.has(index)" :size="12" class="collapse-icon-small" />
                          <ChevronDown v-else :size="12" class="collapse-icon-small" />
                          <span class="toggle-label">{{ t('phrase.afterExecute') }}</span>
                          <Tag
                            v-if="phraseData.content[index].afterExecutePhraseId"
                            variant="success"
                            size="sm"
                            class="config-indicator-small"
                          >
                            {{ t('phrase.configured') }}
                          </Tag>
                        </div>
                      </div>

                      <!-- 执行后事件详情：仅专业模式 -->
                      <Transition name="collapse">
                        <div class="content-item-after-execute" v-show="!isBasicMode && expandedContentItems.has(index)">
                          <div class="form-row">
                            <div class="form-group" style="flex: 1;">
                              <label class="form-label">{{ t('phrase.referencePhrase') }}</label>
                              <Select
                                v-model="phraseData.content[index].afterExecutePhraseId"
                              >
                                <SelectTrigger>
                                  <SelectValue :placeholder="t('phrase.selectReferencePhrase')" />
                                </SelectTrigger>
                                <SelectContent>
                                  <SelectItem
                                    v-for="p in availablePhrases"
                                    :key="p.id"
                                    :value="p.id"
                                    :label="p.name"
                                  >
                                    {{ p.name }}
                                  </SelectItem>
                                </SelectContent>
                              </Select>
                            </div>
                            <div class="form-group" style="min-width: 140px;">
                              <label class="form-label">{{ t('phrase.delayMs') }}</label>
                              <InputNumber
                                v-model="phraseData.content[index].afterExecuteDelay"
                                :min="0"
                                :max="60000"
                                :step="100"
                                :placeholder="t('phrase.delay')"
                              />
                            </div>
                          </div>
                        </div>
                      </Transition>
                    </div>

                    <!-- 操作按钮：仅专业模式 -->
                    <div class="content-actions" v-if="!isBasicMode" v-show="hoveredContentIndex === index || index === phraseData.defaultOutputIndex">
                      <TooltipProvider>
                        <Tooltip>
                          <TooltipTrigger as-child>
                            <Button
                              :variant="index === phraseData.defaultOutputIndex ? 'default' : 'outline'"
                              size="icon"
                              class="action-btn"
                              :class="{ 'is-default-btn': index === phraseData.defaultOutputIndex }"
                              :aria-label="index === phraseData.defaultOutputIndex ? t('phrase.defaultOutputCancelHint') : t('phrase.setDefaultOutputItem')"
                              @click="toggleDefaultOutput(index)"
                            >
                              <Star :size="14" />
                            </Button>
                          </TooltipTrigger>
                          <TooltipContent side="left">
                            {{ index === phraseData.defaultOutputIndex ? t('phrase.defaultOutputCancelHint') : t('phrase.setDefaultOutputItem') }}
                          </TooltipContent>
                        </Tooltip>
                      </TooltipProvider>
                      <Button
                        v-if="phraseData.content.length > 1"
                        variant="destructive"
                        size="icon"
                        class="action-btn"
                        @click="removeContentItem(index)"
                        :title="t('phrase.removeContent')"
                        :aria-label="t('phrase.removeContent')"
                      >
                        <Trash2 :size="14" />
                      </Button>
                    </div>
                  </div>
                </template>
              </draggable>

              <!-- 基础模式：简化显示，只展示第一个内容项 -->
              <div v-else class="content-item basic-mode-item">
                <div class="content-main">
                  <div class="content-input">
                    <MediaInput
                      v-if="phraseData.type === 'image' || phraseData.type === 'file'"
                      v-model="phraseData.content[0].text"
                      :type="phraseData.type"
                    />
                    <KeyCaptureInput
                      v-else-if="phraseData.type === 'key'"
                      v-model="phraseData.content[0].text"
                      mode="key"
                      :placeholder="t('phrase.keyPlaceholder')"
                    />
                    <WebpageInput
                      v-else-if="phraseData.type === 'webpage'"
                      v-model="phraseData.content[0].text"
                      :placeholder="t('phrase.urlPlaceholder')"
                    />
                    <ApplicationInput
                      v-else-if="phraseData.type === 'application'"
                      v-model="phraseData.content[0].text"
                    />
                    <Textarea
                      v-else
                      v-model="phraseData.content[0].text"
                      :rows="3"
                      :placeholder="t('phrase.contentInputPlaceholder')"
                      class="content-textarea"
                      :ref="el => setTextareaRef(0, el)"
                      @focus="saveCursorPosition(0, $event)"
                      @click="saveCursorPosition(0, $event)"
                      @keyup="saveCursorPosition(0, $event)"
                    />
                  </div>
                </div>
              </div>

              <!-- 添加按钮：仅专业模式 -->
              <Button
                v-if="!isBasicMode"
                variant="secondary"
                size="sm"
                @click="addContentItem"
                class="add-content-btn"
                :title="t('phrase.addContent')"
                :aria-label="t('phrase.addContent')"
              >
                <Plus :size="16" />
                <span class="add-content-text">{{ t('phrase.addContent') }}</span>
              </Button>
            </div>
          </div>


        </div>
      </div>
    </Transition>
  </div>
</template>

<script setup>
// TODO 问题46：本文件约1250行，职责过多（表单渲染、动态变量插入、内容项管理、
// 折叠/展开、模式切换、拖拽手柄等）。后续应拆分为多个子组件：
// - PhraseBasicFields (基础字段：名称、类型、隐藏开关)
// - PhraseContentEditor (内容项编辑，含动态变量插入)
// - PhraseAdvancedOptions (高级选项：快捷键、默认输出索引等)
// - PhraseAfterExecuteConfig (执行后事件配置)
// 拆分时需注意保持现有的 v-model 双向绑定和事件 emit 协议不变。
// TODO M44/M45：getTypeLabel 与 getTypeTagVariant 与 PhraseSelectCard.vue 重复实现，
// 后续应提取到 utils/phraseType.js 中统一管理，避免在多处维护类型映射。
import { ref, watch, reactive, computed, nextTick, provide, toRaw } from 'vue'
import { ChevronDown, ChevronRight, Plus, Trash2, Star, GripVertical } from 'lucide-vue-next'
import { Button } from '@/components/ui/button'
import { Input } from '@/components/ui/input'
import { Textarea } from '@/components/ui/textarea'
import { Switch } from '@/components/ui/switch'
import { Tag } from '@/components/ui/tag'
import { Tooltip, TooltipContent, TooltipProvider, TooltipTrigger } from '@/components/ui/tooltip'
import { Select, SelectContent, SelectItem, SelectTrigger, SelectValue } from '@/components/ui/select'
import { InputNumber } from '@/components/ui/input-number'
import { useConfirmDialog } from '@/components/ui/confirm-dialog'
import draggable from 'vuedraggable'
import MediaInput from './inputs/MediaInput.vue'
import KeyCaptureInput from './inputs/KeyCaptureInput.vue'
import WebpageInput from './inputs/WebpageInput.vue'
import ApplicationInput from './inputs/ApplicationInput.vue'
import { normalizePhraseData, createContentItem } from '../utils/phraseDataConverter'
import { deepClone } from '../utils/deepClone'
import { useI18n } from '../i18n'
import { phraseEditorCardKey } from '../utils/injectionKeys'

const { t } = useI18n()
const { confirm } = useConfirmDialog()

const props = defineProps({
  initialData: {
    type: Object,
    default: () => ({})
  },
  categories: {
    type: Array,
    default: () => []
  },
  phrases: {
    type: Array,
    default: () => []
  },
  showDelete: {
    type: Boolean,
    default: false
  },
  defaultCollapsed: {
    type: Boolean,
    default: false
  },
  cardIndex: {
    type: Number,
    default: 0
  }
})

const emit = defineEmits(['update', 'delete', 'focus'])

const phraseData = reactive({
  id: null,
  name: '',
  content: [createContentItem('')],
  categoryIds: [],
  type: 'text',
  hidden: false,
  defaultOutputIndex: null,
  shortcut: null,
  isBasicMode: null
})

const isCollapsed = ref(props.defaultCollapsed)
const isNameEditing = ref(false)
const nameInputRef = ref(null)
const hoveredContentIndex = ref(-1)
const isDragging = ref(false)
const isInitialized = ref(false)
const isBasicMode = ref(false)
const lastLoadedId = ref(null)
const isLoadingFromProps = ref(false)
const textareaRefs = ref({})
// 光标位置信息 (包含卡片索引、内容项索引、光标位置)
const cursorPosition = ref({
  cardIndex: 0,
  contentIndex: 0,
  position: 0
})

provide(phraseEditorCardKey, {
  cursorPosition,
  cardIndex: computed(() => props.cardIndex)
})

// 设置 textarea ref
const setTextareaRef = (index, el) => {
  if (el) {
    // Textarea 组件实例，需要获取内部的 textarea 元素
    const textarea = el.$el?.querySelector('textarea') || el
    textareaRefs.value[index] = textarea
  }
}

// 记录光标位置
const saveCursorPosition = (index, event) => {
  const textarea = event.target
  cursorPosition.value = {
    cardIndex: props.cardIndex,
    contentIndex: index,
    position: textarea.selectionStart || 0
  }
  emit('focus', props.cardIndex)
}

const insertDynamicVariable = (variable) => {
  if (phraseData.type !== 'text') return false
  
  const contentIndex = cursorPosition.value.contentIndex
  const content = phraseData.content[contentIndex]
  if (!content) return false
  
  const text = content.text || ''
  const pos = cursorPosition.value.position
  
  // 在光标位置插入变量
  const newText = text.slice(0, pos) + variable + text.slice(pos)
  content.text = newText
  
  // 更新光标位置到插入内容之后
  nextTick(() => {
    const textarea = textareaRefs.value[contentIndex]
    if (textarea) {
      const newPosition = pos + variable.length
      textarea.focus()
      textarea.setSelectionRange(newPosition, newPosition)
      cursorPosition.value.position = newPosition
    }
  })
  return true
}

// 暴露方法供父组件调用
const getData = () => deepClone(toRaw(phraseData))

defineExpose({
  insertDynamicVariable,
  cursorPosition,
  getData
})

const onDragStart = () => {
  isDragging.value = true
}

const onDragEnd = (evt) => {
  isDragging.value = false
  if (phraseData.defaultOutputIndex !== null) {
    const oldIndex = evt.oldIndex
    const newIndex = evt.newIndex
    if (phraseData.defaultOutputIndex === oldIndex) {
      phraseData.defaultOutputIndex = newIndex
    } else if (oldIndex < phraseData.defaultOutputIndex && newIndex >= phraseData.defaultOutputIndex) {
      phraseData.defaultOutputIndex--
    } else if (oldIndex > phraseData.defaultOutputIndex && newIndex <= phraseData.defaultOutputIndex) {
      phraseData.defaultOutputIndex++
    }
  }
}

// TODO M44/M45：getTypeLabel 与 getTypeTagVariant 与 PhraseSelectCard.vue 重复实现，
// 后续应提取到 utils/phraseType.js 中统一管理，避免在多处维护类型映射。
const getTypeLabel = (type) => {
  const labels = {
    text: t('phrase.text'),
    image: t('phrase.image'),
    file: t('phrase.file'),
    key: t('phrase.key'),
    webpage: t('phrase.webpage'),
    application: t('phrase.application')
  }
  return labels[type] || t('phrase.text')
}

const getTypeTagVariant = (type) => {
  const variants = {
    text: 'default',
    image: 'success',
    file: 'warning',
    key: 'default',
    webpage: 'destructive',
    application: 'secondary'
  }
  return variants[type] || 'default'
}

// M20：监听 initialData 引用变化（而非仅 id），当父组件传入新对象时重新加载数据
// 浅监听引用变化不会带来 deep watch 的性能开销
watch(() => props.initialData, (newVal) => {
  if (newVal && Object.keys(newVal).length > 0) {
    if (isNameEditing.value) {
      return
    }

    isLoadingFromProps.value = true

    const normalizedData = normalizePhraseData(newVal, { includeId: true })

    const isInitialLoad = lastLoadedId.value !== normalizedData.id

    if (isInitialLoad) {
      isInitialized.value = false
      lastLoadedId.value = normalizedData.id
    }

    if (normalizedData.isBasicMode !== null && normalizedData.isBasicMode !== undefined) {
      isBasicMode.value = normalizedData.isBasicMode
    } else {
      const isBasic = normalizedData.content && normalizedData.content.length === 1 && !normalizedData.shortcut
      isBasicMode.value = isBasic
    }

    phraseData.id = normalizedData.id || null
    phraseData.name = normalizedData.name || ''
    phraseData.content = Array.isArray(normalizedData.content)
      ? normalizedData.content.map(item => ({
          text: item.text ?? '',
          afterExecutePhraseId: item.afterExecutePhraseId ?? null,
          afterExecuteDelay: item.afterExecuteDelay ?? 100
        }))
      : [createContentItem(normalizedData.content || '')]
    phraseData.categoryIds = Array.isArray(normalizedData.categoryIds) ? [...normalizedData.categoryIds] : []
    phraseData.type = normalizedData.type || 'text'
    phraseData.hidden = !!normalizedData.hidden
    phraseData.defaultOutputIndex = normalizedData.defaultOutputIndex ?? null
    phraseData.shortcut = normalizedData.shortcut ?? null
    phraseData.isBasicMode = normalizedData.isBasicMode

    if (isInitialLoad) {
      nextTick(() => {
        isInitialized.value = true
        isLoadingFromProps.value = false
      })
    } else {
      isLoadingFromProps.value = false
    }
  }
}, { immediate: true })

// 问题58：保留对 phraseData 的 deep watch，因为需要监听嵌套对象变化以 emit update
// 但 Vue 的响应式系统会自动去重，性能影响在可接受范围内
// M19：emit 深拷贝避免父组件修改反向影响本组件状态，与 finishNameEditing 保持一致
watch(phraseData, (newVal) => {
  if (isInitialized.value && !isLoadingFromProps.value && !isNameEditing.value) {
    emit('update', deepClone(toRaw(newVal)))
  }
}, { deep: true })

watch(isBasicMode, (newVal, oldVal) => {
  phraseData.isBasicMode = newVal
  
  // 从专业模式切换到基础模式时
  if (newVal && !oldVal) {
    // 如果有多个内容项，只保留第一个
    if (phraseData.content.length > 1) {
      const firstItem = { ...phraseData.content[0] }
      phraseData.content = [firstItem]
    }
    // 重置默认输出索引
    phraseData.defaultOutputIndex = null
    // 清空快捷键（基础模式不显示快捷键）
    // phraseData.shortcut = null // 可选：是否清空快捷键
  }
  
  // 从基础模式切换到专业模式时
  if (!newVal && oldVal) {
    // 确保至少有一个内容项
    if (!phraseData.content || phraseData.content.length === 0) {
      phraseData.content = [createContentItem('')]
    }
  }
})



const toggleCollapse = () => {
  isCollapsed.value = !isCollapsed.value
}

const startNameEditing = () => {
  isNameEditing.value = true
  nextTick(() => {
    nameInputRef.value?.focus()
  })
}

const finishNameEditing = () => {
  isNameEditing.value = false
  // M19：与 deep watch 一致，emit 深拷贝避免父组件修改反向影响本组件状态
  emit('update', deepClone(toRaw(phraseData)))
}

const addContentItem = () => {
  phraseData.content.push(createContentItem(''))
}

const removeContentItem = (index) => {
  if (phraseData.content.length > 1) {
    phraseData.content.splice(index, 1)
    // 如果删除的是默认输出项，重置为 null
    if (phraseData.defaultOutputIndex === index) {
      phraseData.defaultOutputIndex = null
    } else if (phraseData.defaultOutputIndex > index) {
      // 如果删除的项在默认输出项之前，需要调整索引
      phraseData.defaultOutputIndex--
    }
  }
}

const expandedContentItems = ref(new Set())

const toggleContentItemExpand = (index) => {
  if (expandedContentItems.value.has(index)) {
    expandedContentItems.value.delete(index)
  } else {
    expandedContentItems.value.add(index)
  }
}

const toggleDefaultOutput = (index) => {
  if (phraseData.defaultOutputIndex === index) {
    phraseData.defaultOutputIndex = null
  } else {
    phraseData.defaultOutputIndex = index
  }
}

const handleDelete = async () => {
  const confirmed = await confirm({
    title: t('phrase.confirmDeleteTitle'),
    message: t('phrase.confirmDeleteCardMessage'),
    type: 'warning'
  })
  if (confirmed) {
    emit('delete')
  }
}

// TODO M36：循环引用检测当前为 O(n*depth) 递归实现，深度较大时性能下降。
// 后续可缓存已检测结果（如按 currentEditingId 缓存 availablePhrases），
// 或改为迭代式遍历避免递归调用栈开销。
const detectCircularReference = (targetPhraseId, currentPhraseId, visited = new Set()) => {
  if (!targetPhraseId) {
    return false
  }
  
  if (visited.has(currentPhraseId)) {
    return false
  }
  visited.add(currentPhraseId)
  
  const currentPhrase = props.phrases.find(p => p.id === currentPhraseId)
  if (!currentPhrase) {
    return false
  }
  
  const contentArray = Array.isArray(currentPhrase.content) ? currentPhrase.content : [currentPhrase.content]
  for (const contentItem of contentArray) {
    const item = typeof contentItem === 'object' && contentItem !== null ? contentItem : { after_execute_phrase_id: null }
    const afterId = item.afterExecutePhraseId ?? item.after_execute_phrase_id
    if (afterId === targetPhraseId) {
      return true
    }
    if (afterId && detectCircularReference(targetPhraseId, afterId, new Set(visited))) {
      return true
    }
  }
  
  return false
}

const availablePhrases = computed(() => {
  if (!props.phrases || props.phrases.length === 0) {
    return []
  }
  
  const currentEditingId = props.initialData?.id
  
  return props.phrases.filter(p => {
    if (currentEditingId && p.id === currentEditingId) {
      return false
    }
    return !detectCircularReference(currentEditingId, p.id)
  })
})
</script>

<style scoped>
/* 折叠过渡动画 */
.collapse-enter-active,
.collapse-leave-active {
  transition: opacity var(--transition-normal);
  overflow: hidden;
}

.collapse-enter-from,
.collapse-leave-to {
  opacity: 0;
  max-height: 0;
  transform: translateY(-5px);
}

.collapse-enter-to,
.collapse-leave-from {
  opacity: 1;
  max-height: 2000px;
  transform: translateY(0);
}

.phrase-editor-card {
  margin: 0 0px var(--spacing-xs-m) 0px;
  background: var(--list-bg);
  border: var(--border-width-thick) solid var(--border-color);
  border-radius: var(--border-radius-large);
  box-shadow: var(--shadow-sm);
  overflow: hidden;
  transition: box-shadow var(--transition-normal);
  flex: 1;
  min-width: 0;
}

.phrase-editor-card:hover {
  box-shadow: var(--shadow-md);
}

.phrase-editor-card.is-collapsed {
  box-shadow: var(--shadow-sm);
}

.card-header {
  display: flex;
  align-items: center;
  justify-content: space-between;
  padding: var(--spacing-sm) var(--spacing-md);
  background: var(--button-bg);
  cursor: pointer;
  user-select: none;
  transition: background var(--transition-normal);
  border-bottom: 1px solid var(--border-color);
}

.card-header:hover {
  background: var(--hover-color);
}

.card-header:focus-visible {
  outline: var(--border-width-thick) solid var(--accent-color);
  outline-offset: -2px;
}

.header-left {
  display: flex;
  align-items: center;
  gap: var(--spacing-sm);
  flex: 1;
  min-width: 0;
}

.collapse-icon-container {
  width: 24px;
  height: 24px;
  display: flex;
  align-items: center;
  justify-content: center;
  border-radius: var(--border-radius-small);
  transition: background var(--transition-normal);
  flex-shrink: 0;
}

.collapse-icon-container:hover {
  background: var(--hover-color);
}

.collapse-icon {
  color: var(--fg-color);
  transition: color var(--transition-normal);
  flex-shrink: 0;
}

.collapse-icon-container:hover .collapse-icon {
  color: var(--accent-color);
}

.name-display {
  flex: 1;
  max-width: 350px;
  min-width: 80px;
  position: relative;
}

.name-text {
  display: block;
  padding: var(--spacing-xs) var(--spacing-sm);
  border-radius: var(--border-radius-small);
  font-size: var(--font-size-md);
  font-weight: var(--font-weight-medium);
  color: var(--fg-color);
  transition: background var(--transition-normal);
  border: 1px solid transparent;
  white-space: nowrap;
  overflow: hidden;
  text-overflow: ellipsis;
}

.name-text:hover {
  background: var(--hover-color);
  border-color: var(--border-color);
}

.name-input {
  font-size: var(--font-size-md);
  font-weight: var(--font-weight-medium);
  width: 100%;
  padding: var(--spacing-xs) var(--spacing-sm);
  border: 1px solid var(--border-color);
  border-radius: var(--border-radius-small);
  background: var(--bg-color);
  color: var(--fg-color);
  transition: border-color var(--transition-normal), box-shadow var(--transition-normal);
}

.name-input:focus {
  outline: none;
  border-color: var(--accent-color);
  box-shadow: var(--ring-shadow-light);
}

.name-display.is-editing .name-input {
  background: var(--bg-color);
  border-radius: var(--border-radius-small);
  box-shadow: var(--ring-shadow-light);
  border-color: var(--accent-color);
}

.header-right {
  display: flex;
  align-items: center;
  gap: var(--spacing-xs-m);
  flex-shrink: 0;
  flex-wrap: wrap;
  justify-content: flex-end;
}

.delete-btn {
  width: 24px;
  height: 24px;
  padding: 0;
  border-radius: var(--border-radius-small);
  transition: background var(--transition-normal);
}

.delete-btn:hover {
  opacity: 0.8;
}

.type-tag {
  font-weight: var(--font-weight-medium);
  transition: background-color var(--transition-normal), color var(--transition-normal), opacity var(--transition-normal);
  padding: 1px var(--spacing-xs-m);
  font-size: var(--font-size-xs);
}

.hidden-switch-wrapper,
.mode-switch-wrapper {
  display: flex;
  align-items: center;
  gap: var(--spacing-xs);
  padding: 3px var(--spacing-xs-m);
  background: var(--button-bg);
  border-radius: var(--border-radius-small);
  cursor: pointer;
  transition: background var(--transition-normal);
  border: 1px solid var(--border-color);
}

.hidden-switch-wrapper:hover,
.mode-switch-wrapper:hover {
  background: var(--hover-color);
}

.hidden-label,
.mode-label {
  font-size: var(--font-size-xs);
  color: var(--fg-color);
  font-weight: var(--font-weight-medium);
}

.card-body {
  padding: var(--spacing-sm) var(--spacing-sm-m);
  background: var(--bg-color);
}

.form-section {
  display: flex;
  flex-direction: column;
  gap: var(--spacing-xs-m);
}

.form-row {
  display: flex;
  gap: var(--spacing-sm);
  flex-wrap: wrap;
  align-items: flex-start;
}

.form-row-options {
  align-items: stretch;
  padding: var(--spacing-xs-m);
  border: none;
  border-radius: var(--border-radius-small);
  gap: var(--spacing-sm);
  display: grid;
  grid-template-columns: 1fr 1fr;
  width: 100%;
  box-sizing: border-box;
  background: transparent;
}

.form-row-options.no-border {
  border-top: none;
  padding-top: 0;
}

/* 确保选择器宽度填满容器
 * body 前缀提升特异性至 (0, 2, 1)，覆盖 shadcn SelectTrigger 的 w-full 工具类 (0, 1, 0)
 */
body .form-row-options :deep(.select-trigger),
body .form-row-options .type-select-trigger,
body .form-row-options .category-select-trigger {
  width: 100%;
  min-width: 0;
}

.form-group {
  display: flex;
  flex-direction: column;
  gap: var(--spacing-xs);
  min-width: 0;
  overflow: hidden;
}

.form-label {
  font-size: var(--font-size-sm);
  font-weight: var(--font-weight-medium);
  color: var(--fg-color);
  margin-bottom: 0;
}

.form-group-shortcut {
  flex: 1;
  min-width: 200px;
}

.form-section-content {
  background: transparent;
  border-radius: 0;
  padding: 0;
  border: none;
  display: flex;
  flex-direction: column;
  gap: var(--spacing-xs-m);
}

.collapse-icon-small {
  color: var(--fg-color);
  transition: transform var(--transition-normal);
  flex-shrink: 0;
}

.content-list {
  display: flex;
  flex-direction: column;
  gap: var(--spacing-xs-m);
  padding: var(--spacing-sm);
  border: none;
  border-radius: var(--border-radius-small);
  background: transparent;
  box-shadow: none;
}

.content-item {
  display: flex;
  align-items: stretch;
  gap: 0;
  padding: 0;
  background: transparent;
  border-radius: var(--border-radius-medium);
  border: var(--border-width-thick) solid var(--border-color);
  transition: border-color var(--transition-normal), box-shadow var(--transition-normal);
  position: relative;
  overflow: hidden;
}

.content-item:hover {
  border-color: var(--border-color);
  box-shadow: var(--shadow-sm);
}

.content-item:focus-within {
  border-color: var(--border-color);
  box-shadow: none;
}

/* 默认项绿色边框：重复 .content-item 提升特异性至 (0, 3, 0)，确保覆盖 .content-item 的 border-color */
.content-item.content-item.is-default {
  border-color: var(--success-color);
  border-width: var(--border-width-thick);
}

.content-main {
  flex: 1;
  min-width: 0;
  margin: 0;
  padding: 0;
  display: flex;
  flex-direction: column;
  width: 100%;
}

.content-input {
  flex: 1;
  min-width: 0;
  margin: 0;
  padding: 0;
  width: 100%;
  display: flex;
}

/* shadcn Textarea 覆盖：body 前缀提升特异性至 (0, 2, 1)，
 * 覆盖 Textarea 组件自带的 border/border-input/bg-background/focus-visible 等工具类 (0, 1, 0)。
 */
body .content-textarea {
  border-radius: 0;
  font-size: var(--font-size-md);
  line-height: var(--line-height-normal);
  border: none;
  box-shadow: none;
  background: transparent;
  resize: vertical;
  padding: var(--spacing-sm-m) var(--spacing-md);
  margin: 0;
  transition: border-color var(--transition-normal), box-shadow var(--transition-normal);
  min-height: 80px;
  width: 100%;
  box-sizing: border-box;
  flex: 1;
  outline: none;
}

body .content-textarea:focus-visible {
  outline: none;
  box-shadow: var(--ring-shadow);
  border: none;
}

.content-item-footer {
  padding: var(--spacing-xs-m) 0;
  border-top: 1px solid var(--border-color);
  margin-top: var(--spacing-xs-m);
}

.after-execute-toggle {
  display: flex;
  align-items: center;
  gap: var(--spacing-xs-m);
  cursor: pointer;
  padding: var(--spacing-xs) var(--spacing-sm);
  border-radius: var(--border-radius-small);
  transition: background var(--transition-normal);
  border: 1px solid transparent;
}

.after-execute-toggle:hover {
  background: var(--hover-color);
  border-color: var(--border-color);
}

.toggle-label {
  font-size: var(--font-size-sm);
  color: var(--fg-color);
  font-weight: var(--font-weight-medium);
  flex: 1;
}

.config-indicator-small {
  font-size: var(--font-size-2xs);
  padding: 1px var(--spacing-xs-m);
  height: 18px;
  line-height: var(--line-height-relaxed);
  font-weight: var(--font-weight-medium);
}

.content-item-after-execute {
  padding: var(--spacing-sm-m);
  background: transparent;
  border-top: 1px solid var(--border-color);
  border-radius: 0 0 var(--border-radius-medium) var(--border-radius-medium);
  margin-top: var(--spacing-xs-m);
}

.drag-handle {
  position: absolute;
  left: calc(-1 * var(--spacing-sm));
  top: calc(-1 * var(--spacing-sm));
  width: 20px;
  height: 20px;
  display: flex;
  align-items: center;
  justify-content: center;
  cursor: grab;
  color: var(--text-secondary);
  background: transparent;
  border: 1px solid transparent;
  border-radius: var(--border-radius-small);
  z-index: var(--z-bar);
  transition: color var(--transition-normal), background var(--transition-normal);
}

.drag-handle:hover {
  color: var(--accent-color);
  background: var(--hover-color);
  border-color: var(--border-color);
}

.drag-handle:active {
  cursor: grabbing;
}

.ghost-item {
  opacity: 0.6;
  background: var(--accent-color-light);
  border: 2px dashed var(--accent-color);
}

.content-actions {
  position: absolute;
  right: var(--spacing-xs-m);
  top: var(--spacing-xs-m);
  display: flex;
  flex-direction: column;
  align-items: center;
  justify-content: center;
  gap: var(--spacing-xs);
  z-index: var(--z-bar);
  background: transparent;
  padding: 3px;
  border-radius: var(--border-radius-small);
  transition: background var(--transition-normal);
}

.content-actions:hover {
  background: var(--hover-color);
}

.action-btn {
  width: 24px;
  height: 24px;
  padding: 0;
  flex-shrink: 0;
  border-radius: var(--border-radius-small);
  transition: background-color var(--transition-normal), border-color var(--transition-normal), color var(--transition-normal);
}

.action-btn.is-default-btn {
  background-color: var(--success-color);
  border-color: var(--success-color);
  color: var(--white);
}

.action-btn.is-default-btn:hover {
  background-color: var(--success-color);
  border-color: var(--success-color);
  opacity: 0.9;
}

.add-content-btn {
  width: 100%;
  height: var(--icon-btn-size);
  border-radius: var(--border-radius-medium);
  padding: 0 var(--spacing-sm-m);
  margin: var(--spacing-2xs) auto 0 auto;
  color: var(--accent-color);
  border: 1.5px dashed var(--border-color);
  background: transparent;
  display: flex;
  align-items: center;
  justify-content: center;
  gap: var(--spacing-xs-m);
  transition: background var(--transition-normal), border-color var(--transition-normal);
  font-weight: var(--font-weight-medium);
  font-size: var(--font-size-sm);
}

.add-content-btn:hover {
  background: var(--hover-color);
  color: var(--accent-color);
  border-color: var(--accent-color);
}

.add-content-text {
  font-size: var(--font-size-md);
  font-weight: var(--font-weight-medium);
}

/* 基础模式样式 */
.basic-mode-item {
  border-color: var(--accent-color);
  border-width: var(--border-width-thick);
  background: transparent;
}

.content-list {
  transition: padding var(--transition-normal);
}

/* 响应式设计 */
@media (max-width: 768px) {
  .header-right {
    flex-wrap: wrap;
    gap: var(--spacing-xs-m);
  }
  
  .form-row {
    flex-direction: column;
    gap: var(--spacing-sm);
  }
  
  .form-group-shortcut {
    flex: 1;
    min-width: 100%;
  }
  
  .form-group-type,
  .form-group-category {
    flex: 1;
    min-width: 0;
  }
  
  .content-item {
    padding: var(--spacing-sm-m);
  }
  
  .card-body {
    padding: var(--spacing-sm-m);
  }
}
</style>
