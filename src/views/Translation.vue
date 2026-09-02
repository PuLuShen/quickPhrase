<template>
  <div class="page-container">
    <h2>{{ t('translation.title') }}</h2>
    <p>{{ t('translation.description') }}</p>
  </div>
</template>

<script setup>
import { useI18n } from '@/i18n'

const { t } = useI18n()
</script>
