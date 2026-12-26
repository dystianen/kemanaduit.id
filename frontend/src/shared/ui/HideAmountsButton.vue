<script setup lang="ts">
import { useI18n } from 'vue-i18n'
import { Eye, EyeOff } from 'lucide-vue-next'
import { amountsHidden, setAmountsHidden } from '@/shared/lib/privacy'

const { t } = useI18n()
</script>

<template>
  <button
    type="button"
    data-test="hide-amounts"
    :class="[
      'grid size-11 shrink-0 place-items-center rounded-full transition-[background-color,scale] active:scale-[0.97]',
      amountsHidden ? 'bg-fg text-on-accent' : 'glass text-fg hover:bg-glass-strong',
    ]"
    :aria-pressed="amountsHidden"
    :aria-label="t('privacy.toggle')"
    :title="amountsHidden ? t('privacy.show') : t('privacy.hide')"
    @click="setAmountsHidden(!amountsHidden)"
  >
    <EyeOff v-if="amountsHidden" :size="19" :stroke-width="1.75" aria-hidden="true" />
    <Eye v-else :size="19" :stroke-width="1.75" aria-hidden="true" />
  </button>
</template>
