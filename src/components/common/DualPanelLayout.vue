<template>
  <div class="dual-panel-layout">
    <div class="panel left-panel">
      <div class="panel-header" v-if="$slots.leftHeader">
        <slot name="leftHeader" />
      </div>
      <div class="panel-content">
        <slot name="left" />
      </div>
    </div>
    
    <div class="panel-divider"></div>
    
    <div class="panel right-panel">
      <div class="panel-header" v-if="$slots.rightHeader">
        <slot name="rightHeader" />
      </div>
      <div class="panel-content">
        <slot name="right" />
      </div>
    </div>
  </div>
</template>

<script setup>
defineProps({
  leftPanelClass: {
    type: String,
    default: ''
  },
  rightPanelClass: {
    type: String,
    default: ''
  }
})
</script>

<style scoped>
.dual-panel-layout {
  display: flex;
  gap: 0;
  height: 100%;
  width: 100%;
}

.panel {
  flex: 1;
  display: flex;
  flex-direction: column;
  min-width: 0;
  overflow: hidden;
}

.left-panel {
  padding-right: var(--spacing-md);
}

.right-panel {
  padding-left: var(--spacing-md);
}

.panel-header {
  flex-shrink: 0;
  margin-bottom: var(--spacing-sm);
}

.panel-content {
  flex: 1;
  display: flex;
  flex-direction: column;
  min-height: 0;
  overflow-y: auto;
  overflow-x: hidden;
}

.panel-divider {
  width: 1px;
  background: var(--border-color);
  flex-shrink: 0;
}

@media (max-width: 768px) {
  .dual-panel-layout {
    flex-direction: column;
  }
  
  .panel-divider {
    width: 100%;
    height: 1px;
    margin: var(--spacing-lg) 0;
  }
  
  .left-panel,
  .right-panel {
    padding: 0;
  }
}
</style>
