<template>
  <div class="page-container">
    <h2>{{ t('jsonFormatter.title') }}</h2>
    <p>{{ t('jsonFormatter.description') }}</p>
  </div>
</template>

<script setup>
import { useI18n } from '@/i18n'

const { t } = useI18n()
</script>
