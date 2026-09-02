<template>
  <div v-if="text.trim()" class="quote-shell">
    <div ref="viewportRef" class="quote-viewport" :class="{ 'is-overflowing': overflowing }" :title="text">
      <div ref="contentRef" class="quote-content">
        <Sparkles :size="14" class="quote-icon" />
        <span>{{ text }}</span>
        <template v-if="overflowing">
          <span class="quote-gap" aria-hidden="true">◆</span>
          <span aria-hidden="true">{{ text }}</span>
        </template>
      </div>
      <button class="quote-refresh" type="button" :title="refreshLabel" :aria-label="refreshLabel" @click.stop="emit('refresh')">
        <RefreshCw :size="14" />
      </button>
    </div>
  </div>
</template>

<script setup>
import { nextTick, onMounted, onUnmounted, ref, watch } from 'vue'
import { RefreshCw, Sparkles } from 'lucide-vue-next'

const props = defineProps({
  text: { type: String, default: '' },
  refreshLabel: { type: String, default: '刷新语录' },
})
const emit = defineEmits(['refresh'])
const viewportRef = ref(null)
const contentRef = ref(null)
const overflowing = ref(false)
let observer = null

const measure = async () => {
  await nextTick()
  const viewport = viewportRef.value
  const content = contentRef.value
  if (!viewport || !content) return
  // 未复制内容时测量；留出少量余量，避免字体亚像素误差触发无意义滚动。
  overflowing.value = content.scrollWidth > viewport.clientWidth + 4
}

watch(() => props.text, measure)
onMounted(() => {
  observer = new ResizeObserver(measure)
  if (viewportRef.value) observer.observe(viewportRef.value)
  measure()
})
onUnmounted(() => observer?.disconnect())
</script>

<style scoped>
.quote-shell { position: relative; z-index: calc(var(--z-bar) - 1); height: 28px; flex: 0 0 28px; }
.quote-viewport { position: absolute; inset: 0; overflow: hidden; padding: 0 38px 0 12px; border-bottom: 1px solid var(--border-color); background: color-mix(in srgb, var(--accent-color) 9%, var(--bg-color)); box-shadow: var(--shadow-sm); }
.quote-content { min-width: max-content; height: 27px; display: flex; align-items: center; gap: 8px; color: var(--text-secondary); font-size: 12px; line-height: 20px; }
.quote-icon { flex: 0 0 auto; color: var(--accent-color); }
.quote-gap { margin: 0 36px; color: var(--accent-color); }
.is-overflowing .quote-content { animation: quote-scroll 24s linear infinite; }
.quote-refresh { position: absolute; z-index: 2; top: 3px; right: 7px; width: 22px; height: 22px; display: grid; place-items: center; border: 0; border-radius: var(--radius-sm); color: var(--text-muted); background: color-mix(in srgb, var(--card-bg) 86%, transparent); cursor: pointer; opacity: .72; }
.quote-refresh:hover { color: var(--accent-color); background: var(--hover-color); opacity: 1; }
.quote-refresh:focus-visible { outline: 2px solid var(--accent-color); outline-offset: 1px; }
.quote-viewport:hover { bottom: auto; height: auto; min-height: 28px; overflow: visible; padding: 7px 38px 7px 12px; border: 1px solid var(--border-color); border-top: 0; background-color: var(--card-bg); box-shadow: var(--shadow-lg); }
.quote-viewport:hover .quote-content { min-width: 0; height: auto; white-space: pre-wrap; overflow-wrap: anywhere; animation: none; align-items: flex-start; }
.quote-viewport:hover .quote-gap,
.quote-viewport:hover .quote-gap + span { display: none; }
@keyframes quote-scroll { from { transform: translateX(0); } to { transform: translateX(calc(-50% - 18px)); } }
@media (prefers-reduced-motion: reduce) { .is-overflowing .quote-content { animation: none; } }
</style>
