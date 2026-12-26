<script setup lang="ts">
import { computed, ref, watch } from 'vue'
import { useI18n } from 'vue-i18n'
import { authApi } from '@/features/auth/api'
import { useSessionStore } from '@/features/auth/store'
import { ApiError } from '@/shared/api/client'
import { addDays, formatShortDate, periodRange, todayInTimezone } from '@/shared/lib/period'
import AppInput from '@/shared/ui/AppInput.vue'
import { useToast } from '@/shared/ui/useToast'

const session = useSessionStore()
const toast = useToast()
const { t } = useI18n()

const PRESETS = [1, 25, 31]
const day = ref(session.me?.period_start_day ?? 1)
const custom = ref(!PRESETS.includes(day.value))
const customText = ref(String(day.value))
const saving = ref(false)

const label = (d: number) =>
  d === 31 ? t('settings.cycle.endOfMonth') : t('settings.cycle.day', { n: d })

async function save(d: number) {
  if (d === session.me?.period_start_day) return
  saving.value = true
  try {
    session.setMe(await authApi.patchMe({ period_start_day: d }))
  } catch (e) {
    toast.error(e instanceof ApiError ? e.message : t('common.saveFailed'))
  } finally {
    saving.value = false
  }
}

function pick(d: number) {
  custom.value = false
  day.value = d
  customText.value = String(d)
  void save(d)
}

const customError = computed(() => {
  const n = Number(customText.value)
  return Number.isInteger(n) && n >= 1 && n <= 31 ? null : t('settings.cycle.customError')
})
watch(customText, () => {
  if (!customError.value) day.value = Number(customText.value)
})
function saveCustom() {
  if (!customError.value) void save(day.value)
}

const preview = computed(() => {
  const r = periodRange('month', todayInTimezone(session.me?.timezone ?? 'Asia/Jakarta'), day.value)
  return { from: formatShortDate(r.from), next: formatShortDate(addDays(r.to, 1)) }
})
</script>

<template>
  <div class="flex flex-col gap-4" data-test="setup-cycle">
    <div class="flex flex-wrap gap-2" role="group" :aria-label="t('settings.cycle.groupAria')">
      <button
        v-for="p in PRESETS"
        :key="p"
        type="button"
        :aria-pressed="!custom && day === p"
        :data-test="`setup-cycle-${p}`"
        :disabled="saving"
        :class="[
          'glass h-11 rounded-full px-4 text-sm font-semibold transition-colors',
          !custom && day === p ? 'bg-fg text-on-accent' : 'text-fg-muted hover:text-fg',
        ]"
        @click="pick(p)"
      >
        {{ label(p) }}
      </button>
      <button
        type="button"
        :aria-pressed="custom"
        :class="[
          'glass h-11 rounded-full px-4 text-sm font-semibold transition-colors',
          custom ? 'bg-fg text-on-accent' : 'text-fg-muted hover:text-fg',
        ]"
        @click="custom = true"
      >
        {{ t('common.otherEllipsis') }}
      </button>
    </div>
    <AppInput
      v-if="custom"
      v-model="customText"
      class="sm:max-w-48"
      :label="t('settings.cycle.customLabel')"
      type="number"
      inputmode="numeric"
      min="1"
      max="31"
      :error="customError"
      @blur="saveCustom"
      @keydown.enter.prevent="saveCustom"
    />
    <p
      class="rounded-inner border border-glass-border bg-glass px-4 py-3 text-sm text-fg-muted"
      aria-live="polite"
    >
      {{ t('setup.cycle.preview', { from: preview.from, next: preview.next }) }}
    </p>
  </div>
</template>
