<template>
  <Popover v-if="phrase.type === 'image' && !phrase.hidden">
    <PopoverTrigger as-child>
      <Button 
        variant="ghost" 
        size="icon"
        class="preview-btn"
        @click.stop
      >
        <Image :size="14" />
      </Button>
    </PopoverTrigger>
    <PopoverContent 
      side="right" 
      :style="{ width: imagePaths.length === 1 ? '220px' : '280px' }"
      class="image-popover-content"
    >
      <div :class="['image-preview-container', { 'single': imagePaths.length === 1 }]">
        <template v-if="imagePaths.length === 1">
          <img 
            v-if="shouldLoad"
            :src="getImageUrl(imagePaths[0])" 
            class="single-image"
            loading="lazy"
          />
        </template>
        <template v-else>
          <div 
            v-for="(path, idx) in imagePaths.slice(0, 9)" 
            :key="idx"
            class="grid-image-item"
          >
            <img 
              v-if="shouldLoad"
              :src="getImageUrl(path)" 
              class="grid-image"
              loading="lazy"
            />
          </div>
        </template>
      </div>
    </PopoverContent>
  </Popover>
</template>

<script setup>
import { computed } from 'vue'
import { Image } from 'lucide-vue-next'
import { Button } from '@/components/ui/button'
import { Popover, PopoverContent, PopoverTrigger } from '@/components/ui/popover'

const props = defineProps({
  phrase: {
    type: Object,
    required: true
  },
  isTauri: {
    type: Boolean,
    required: true
  },
  getImageUrl: {
    type: Function,
    required: true
  },
  getImagePaths: {
    type: Function,
    required: true
  }
})

const imagePaths = computed(() => {
  return props.getImagePaths(props.phrase.content)
})

const shouldLoad = computed(() => {
  return props.phrase.type === 'image' && !props.phrase.hidden
})
</script>

<style scoped>
.preview-btn {
  opacity: 0;
  transition: opacity var(--transition-fast);
  margin-left: var(--spacing-xs);
  flex-shrink: 0;
  width: 24px;
  height: 24px;
  padding: 0;
}

.preview-btn:hover {
  transform: translateY(-1px);
  box-shadow: var(--shadow-sm);
}

.preview-btn:active {
  transform: translateY(0);
  box-shadow: none;
}

.table-row:hover .preview-btn {
  opacity: 1;
}

.image-preview-container {
  display: grid;
  gap: var(--spacing-sm);
}

.image-preview-container.single {
  display: flex;
  justify-content: center;
  align-items: center;
}

.single-image {
  max-width: 200px;
  max-height: 200px;
  object-fit: contain;
}

.image-preview-container:not(.single) {
  grid-template-columns: repeat(3, 1fr);
}

.grid-image-item {
  width: 80px;
  height: 80px;
  display: flex;
  align-items: center;
  justify-content: center;
  overflow: hidden;
  border-radius: var(--border-radius-small);
  background-color: var(--bg-color);
}

.grid-image {
  width: 100%;
  height: 100%;
  object-fit: cover;
}
</style>
