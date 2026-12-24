<script setup lang="ts">
import { BellRing } from 'lucide-vue-next'
import { computed, ref } from 'vue'
import { useI18n } from 'vue-i18n'
import { authApi } from '@/features/auth/api'
import { useSessionStore } from '@/features/auth/store'
import { ApiError } from '@/shared/api/client'
import type { MePatch } from '@/shared/api/types'
import AppSelect from '@/shared/ui/AppSelect.vue'
import GlassCard from '@/shared/ui/GlassCard.vue'
import { useToast } from '@/shared/ui/useToast'

const session = useSessionStore()
const toast = useToast()
const { t } = useI18n()

const HOURS = Array.from({ length: 24 }, (_, h) => ({
  value: String(h),
  label: `${String(h).padStart(2, '0')}:00`,
}))

const me = computed(() => session.me)
const saving = ref<keyof MePatch | null>(null)

/** Each control saves on change; the session copy updates from the server reply. */
async function save(patch: MePatch, key: keyof MePatch) {
  if (saving.value) return
  saving.value = key
  try {
    session.setMe(await authApi.patchMe(patch))
    toast.success(t('settings.reminders.saved'))
  } catch (e) {
    toast.error(e instanceof ApiError ? e.message : t('common.saveFailed'))
  } finally {
    saving.value = null
  }
}

const hour = computed({
  get: () => String(me.value?.reminder_hour ?? 20),
  set: (v: string) => void save({ reminder_hour: Number(v) }, 'reminder_hour'),
})

const rows = computed(() => [
  {
    key: 'reminder_enabled' as const,
    title: t('settings.reminders.daily'),
    desc: t('settings.reminders.dailyDesc'),
    on: me.value?.reminder_enabled ?? false,
  },
  {
    key: 'weekly_summary' as const,
    title: t('settings.reminders.weekly'),
    desc: t('settings.reminders.weeklyDesc'),
    on: me.value?.weekly_summary ?? false,
  },
])
</script>

<template>
  <GlassCard
    as="section"
    padding="none"
    class="p-5 md:p-6"
    aria-labelledby="reminders-heading"
    data-test="reminders-card"
  >
    <h2 id="reminders-heading" class="flex items-center gap-2 text-xl text-fg">
      <BellRing class="text-accent" :size="20" :stroke-width="1.75" aria-hidden="true" />
      {{ t('settings.reminders.title') }}
    </h2>
    <p class="mt-1 text-sm text-fg-muted">{{ t('settings.reminders.desc') }}</p>

    <ul class="mt-4 flex flex-col gap-2">
      <li
        v-for="r in rows"
        :key="r.key"
        class="flex flex-col gap-3 rounded-inner border border-glass-border bg-glass px-4 py-3"
      >
        <div class="flex items-start gap-3">
          <div class="min-w-0 flex-1">
            <p :id="`${r.key}-label`" class="text-sm font-semibold text-fg">{{ r.title }}</p>
            <p class="mt-0.5 text-xs text-fg-muted">{{ r.desc }}</p>
          </div>
          <button
            type="button"
            role="switch"
            :aria-checked="r.on"
            :aria-labelledby="`${r.key}-label`"
            :data-test="`switch-${r.key}`"
            :disabled="saving != null"
            :class="[
              'relative mt-0.5 h-7 w-12 shrink-0 rounded-full transition-colors disabled:opacity-60',
              r.on ? 'bg-accent' : 'bg-glass-strong',
            ]"
            @click="save({ [r.key]: !r.on }, r.key)"
          >
            <span
              :class="[
                'absolute top-1 left-1 size-5 rounded-full transition-transform',
                r.on ? 'translate-x-5 bg-on-accent' : 'bg-fg-muted',
              ]"
              aria-hidden="true"
            />
          </button>
        </div>
        <div v-if="r.key === 'reminder_enabled' && r.on" class="sm:max-w-48">
          <AppSelect
            v-model="hour"
            :label="t('settings.reminders.hour')"
            data-test="reminder-hour"
            :options="HOURS"
            :disabled="saving != null"
          />
        </div>
      </li>
    </ul>
  </GlassCard>
</template>
