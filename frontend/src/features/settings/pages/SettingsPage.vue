<script setup lang="ts">
import { useI18n } from 'vue-i18n'
import { Languages, ListChecks, LogOut } from 'lucide-vue-next'
import { computed, ref, watch } from 'vue'
import { useRouter } from 'vue-router'
import { authApi } from '@/features/auth/api'
import { useSessionStore } from '@/features/auth/store'
import { ApiError } from '@/shared/api/client'
import type { Language, Me, MePatch } from '@/shared/api/types'
import {
  addDays,
  deviceTimezone,
  formatShortDate,
  periodLabel,
  periodRange,
  todayInTimezone,
} from '@/shared/lib/period'
import AppButton from '@/shared/ui/AppButton.vue'
import AppInput from '@/shared/ui/AppInput.vue'
import AppSelect from '@/shared/ui/AppSelect.vue'
import FormAlert from '@/shared/ui/FormAlert.vue'
import GlassCard from '@/shared/ui/GlassCard.vue'
import { useToast } from '@/shared/ui/useToast'
import InstallAppCard from '../components/InstallAppCard.vue'
import LinkedAccountsCard from '../components/LinkedAccountsCard.vue'
import NotificationsCard from '../components/NotificationsCard.vue'
import PrivacyCard from '../components/PrivacyCard.vue'
import RemindersCard from '../components/RemindersCard.vue'

const session = useSessionStore()
const router = useRouter()
const toast = useToast()
const { t } = useI18n()

const OTHER = '__other__'
const AUTO = '__auto__'
const device = deviceTimezone()
const ZONES = ['Asia/Jakarta', 'Asia/Makassar', 'Asia/Jayapura']
const ZONE_OPTIONS = [
  { value: 'Asia/Jakarta', label: 'WIB — Asia/Jakarta' },
  { value: 'Asia/Makassar', label: 'WITA — Asia/Makassar' },
  { value: 'Asia/Jayapura', label: 'WIT — Asia/Jayapura' },
]
const zoneLabel = (tz: string) => ZONE_OPTIONS.find((o) => o.value === tz)?.label ?? tz
const zoneOptions = computed(() => [
  ...(device ? [{ value: AUTO, label: t('settings.zoneAuto', { zone: zoneLabel(device) }) }] : []),
  ...ZONE_OPTIONS,
  { value: OTHER, label: t('common.otherEllipsis') },
])

const name = ref('')
const zone = ref<string>('Asia/Jakarta')
const otherZone = ref('')
const nameError = ref<string | null>(null)
const zoneError = ref<string | null>(null)
const error = ref<string | null>(null)
const saving = ref(false)

let filled = false

function reset(m: Me) {
  name.value = m.display_name
  zone.value = m.timezone_auto && device ? AUTO : ZONES.includes(m.timezone) ? m.timezone : OTHER
  otherZone.value = ZONES.includes(m.timezone) ? '' : m.timezone
}
// Filled once from the session; later session updates (refresh, group switch) must not
// overwrite unsaved edits. A successful save resets the form from the server response.
watch(
  () => session.me,
  (m) => {
    if (m && !filled) {
      filled = true
      reset(m)
    }
  },
  { immediate: true },
)
watch(name, () => (nameError.value = null))
watch([zone, otherZone], () => (zoneError.value = null))

const timezone = computed(() =>
  zone.value === AUTO ? (device ?? '') : zone.value === OTHER ? otherZone.value.trim() : zone.value,
)

function validate(): MePatch | null {
  const n = name.value.trim()
  const len = [...n].length
  nameError.value = len === 0 ? t('settings.nameRequired') : len > 64 ? t('settings.nameMax') : null
  zoneError.value = timezone.value ? null : t('settings.zoneRequired')
  if (nameError.value || zoneError.value) return null
  return { display_name: n, timezone: timezone.value, timezone_auto: zone.value === AUTO }
}

async function save() {
  error.value = null
  const patch = validate()
  if (!patch) return
  saving.value = true
  try {
    // Overview/Summary read the period and timezone from the session, so they follow at once.
    const updated = await authApi.patchMe(patch)
    session.setMe(updated)
    reset(updated)
    toast.success(t('settings.saved'))
  } catch (e) {
    error.value = e instanceof ApiError ? e.message : t('common.saveFailed')
    if (!(e instanceof ApiError && e.status === 422)) toast.error(error.value)
  } finally {
    saving.value = false
  }
}

// --- Siklus bulanan (payday cutoff) ---
const PRESETS = [1, 25, 31].map((value) => ({ value }))
const presetLabel = (day: number) =>
  day === 31 ? t('settings.cycle.endOfMonth') : t('settings.cycle.day', { n: day })
const cycleDay = ref(1)
const customOpen = ref(false)
const customText = ref('1')
const cycleError = ref<string | null>(null)
const cycleFormError = ref<string | null>(null)
const cycleSaving = ref(false)

function resetCycle(m: Me) {
  cycleDay.value = m.period_start_day
  customText.value = String(m.period_start_day)
  customOpen.value = !PRESETS.some((p) => p.value === m.period_start_day)
  cycleError.value = null
}
let cycleFilled = false
watch(
  () => session.me,
  (m) => {
    if (m && !cycleFilled) {
      cycleFilled = true
      resetCycle(m)
    }
  },
  { immediate: true },
)

function pickPreset(v: number) {
  customOpen.value = false
  cycleDay.value = v
  customText.value = String(v)
  cycleError.value = null
  cycleFormError.value = null
}
function pickCustom() {
  customOpen.value = true
}
function onCustomInput() {
  cycleFormError.value = null
  const text = String(customText.value).trim()
  const n = Number(text)
  if (text !== '' && Number.isInteger(n) && n >= 1 && n <= 31) {
    cycleDay.value = n
    cycleError.value = null
  } else {
    cycleError.value = t('settings.cycle.customError')
  }
}
watch(customText, onCustomInput)

const preview = computed(() => {
  if (cycleError.value) return null
  const r = periodRange(
    'month',
    todayInTimezone(session.me?.timezone ?? 'Asia/Jakarta'),
    cycleDay.value,
  )
  return {
    current: periodLabel('month', r),
    next: formatShortDate(addDays(r.to, 1)),
  }
})

async function saveCycle() {
  cycleFormError.value = null
  if (cycleError.value) return
  cycleSaving.value = true
  try {
    const updated = await authApi.patchMe({ period_start_day: cycleDay.value })
    session.setMe(updated)
    resetCycle(updated)
    toast.success(t('settings.cycle.saved'))
  } catch (e) {
    cycleFormError.value = e instanceof ApiError ? e.message : t('common.saveFailed')
    if (!(e instanceof ApiError && e.status === 422)) toast.error(cycleFormError.value)
  } finally {
    cycleSaving.value = false
  }
}

// --- Bahasa / Language ---
const LANGUAGES: { value: Language; label: string }[] = [
  { value: 'id', label: 'Bahasa Indonesia' },
  { value: 'en', label: 'English' },
]
const languageSaving = ref<Language | null>(null)

/** Saves at once; `setMe` switches the UI (no reload) and refetches server-localized data. */
async function pickLanguage(language: Language) {
  if (languageSaving.value || session.me?.language === language) return
  languageSaving.value = language
  try {
    const updated = await authApi.patchMe({ language })
    session.setMe(updated)
    // Already in the new language.
    toast.success(t('settings.language.saved'))
  } catch (e) {
    toast.error(e instanceof ApiError ? e.message : t('common.saveFailed'))
  } finally {
    languageSaving.value = null
  }
}

const loggingOut = ref(false)
async function logout() {
  loggingOut.value = true
  try {
    await session.logout()
  } catch {
    toast.error(t('common.logoutFailed'))
  } finally {
    loggingOut.value = false
  }
  await router.replace({ name: 'login' })
}
</script>

<template>
  <div class="stagger grid items-start gap-5 lg:grid-cols-2">
    <div class="flex flex-col gap-5" role="group" aria-labelledby="settings-account">
      <p
        id="settings-account"
        class="px-1 text-xs font-semibold tracking-wider text-fg-subtle uppercase"
      >
        {{ t('settings.groups.account') }}
      </p>
      <GlassCard as="section" padding="none" class="p-5 md:p-6" aria-labelledby="profile-heading">
        <h2 id="profile-heading" class="text-xl text-fg">{{ t('settings.profile') }}</h2>
        <p class="mt-1 text-sm text-fg-muted">{{ t('settings.profileDesc') }}</p>

        <form
          class="mt-6 flex flex-col gap-5"
          data-test="settings-form"
          novalidate
          @submit.prevent="save"
        >
          <AppInput
            v-model="name"
            :label="t('settings.displayName')"
            :hint="t('settings.nameHint')"
            data-test="settings-name"
            maxlength="64"
            autocomplete="nickname"
            :error="nameError"
          />

          <div class="flex flex-col gap-3">
            <AppSelect
              v-model="zone"
              :label="t('settings.timezone')"
              data-test="settings-zone"
              :options="zoneOptions"
              :hint="zone === AUTO ? t('settings.zoneAutoHint') : undefined"
            />
            <AppInput
              v-if="zone === OTHER"
              v-model="otherZone"
              :label="t('settings.otherZone')"
              data-test="settings-zone-other"
              :placeholder="t('settings.zonePlaceholder')"
              autocomplete="off"
              autocapitalize="off"
              spellcheck="false"
              :hint="t('settings.zoneHint')"
              :error="zoneError"
            />
          </div>

          <FormAlert v-if="error" :message="error" />

          <div class="flex justify-end">
            <AppButton type="submit" variant="primary" :loading="saving">{{
              t('common.save')
            }}</AppButton>
          </div>
        </form>
      </GlassCard>
      <GlassCard
        as="section"
        padding="none"
        class="p-5 md:p-6"
        aria-labelledby="language-heading"
        data-test="language-card"
      >
        <h2 id="language-heading" class="flex items-center gap-2 text-xl text-fg">
          <Languages class="text-accent" :size="20" :stroke-width="1.75" aria-hidden="true" />
          {{ t('settings.language.title') }}
        </h2>
        <p class="mt-1 text-sm text-fg-muted">{{ t('settings.language.desc') }}</p>
        <div
          class="mt-4 flex flex-wrap gap-2"
          role="group"
          :aria-label="t('settings.language.aria')"
        >
          <AppButton
            v-for="l in LANGUAGES"
            :key="l.value"
            size="sm"
            :lang="l.value"
            :variant="session.me?.language === l.value ? 'primary' : 'ghost'"
            :aria-pressed="session.me?.language === l.value"
            :loading="languageSaving === l.value"
            :disabled="languageSaving != null && languageSaving !== l.value"
            :data-test="`language-${l.value}`"
            @click="pickLanguage(l.value)"
          >
            {{ l.label }}
          </AppButton>
        </div>
      </GlassCard>
      <LinkedAccountsCard />
      <PrivacyCard />

      <GlassCard as="section" padding="none" class="p-5 md:p-6" aria-labelledby="guide-heading">
        <h2 id="guide-heading" class="text-xl text-fg">{{ t('setup.settings.title') }}</h2>
        <p class="mt-1 text-sm text-fg-muted">{{ t('setup.settings.desc') }}</p>
        <AppButton
          class="mt-4"
          variant="ghost"
          :to="{ name: 'setup' }"
          data-test="settings-open-guide"
        >
          <ListChecks :size="18" :stroke-width="1.75" aria-hidden="true" />
          {{ t('setup.settings.open') }}
        </AppButton>
      </GlassCard>

      <GlassCard as="section" padding="none" class="p-5 md:p-6" aria-labelledby="session-heading">
        <h2 id="session-heading" class="text-xl text-fg">{{ t('settings.session') }}</h2>
        <p class="mt-1 text-sm text-fg-muted">{{ t('settings.sessionDesc') }}</p>
        <AppButton class="mt-4" variant="danger" :loading="loggingOut" @click="logout">
          <LogOut :size="18" :stroke-width="1.75" aria-hidden="true" />
          {{ t('common.logout') }}
        </AppButton>
      </GlassCard>
    </div>

    <div class="flex flex-col gap-5" role="group" aria-labelledby="settings-reports">
      <p
        id="settings-reports"
        class="px-1 text-xs font-semibold tracking-wider text-fg-subtle uppercase"
      >
        {{ t('settings.groups.reports') }}
      </p>
      <GlassCard as="section" padding="none" class="p-5 md:p-6" aria-labelledby="cycle-heading">
        <h2 id="cycle-heading" class="text-xl text-fg">{{ t('settings.cycle.title') }}</h2>
        <p class="mt-1 text-sm text-fg-muted">{{ t('settings.cycle.desc') }}</p>

        <form
          class="mt-5 flex flex-col gap-4"
          data-test="cycle-form"
          novalidate
          @submit.prevent="saveCycle"
        >
          <div
            class="flex flex-wrap gap-2"
            role="group"
            :aria-label="t('settings.cycle.groupAria')"
          >
            <button
              v-for="p in PRESETS"
              :key="p.value"
              type="button"
              :data-test="`cycle-preset-${p.value}`"
              :aria-pressed="!customOpen && cycleDay === p.value"
              :class="[
                'glass h-11 rounded-full px-4 text-sm font-semibold transition-colors',
                !customOpen && cycleDay === p.value
                  ? 'bg-fg text-on-accent'
                  : 'text-fg-muted hover:text-fg',
              ]"
              @click="pickPreset(p.value)"
            >
              {{ presetLabel(p.value) }}
            </button>
            <button
              type="button"
              data-test="cycle-preset-other"
              :aria-pressed="customOpen"
              :class="[
                'glass h-11 rounded-full px-4 text-sm font-semibold transition-colors',
                customOpen ? 'bg-fg text-on-accent' : 'text-fg-muted hover:text-fg',
              ]"
              @click="pickCustom"
            >
              {{ t('common.otherEllipsis') }}
            </button>
          </div>

          <AppInput
            v-if="customOpen"
            v-model="customText"
            class="sm:max-w-48"
            :label="t('settings.cycle.customLabel')"
            data-test="cycle-custom"
            type="number"
            inputmode="numeric"
            min="1"
            max="31"
            :error="cycleError"
          />

          <div
            class="rounded-inner border border-glass-border bg-glass px-4 py-3 text-sm"
            data-test="cycle-preview"
            aria-live="polite"
          >
            <template v-if="preview">
              <p class="text-fg">{{ t('settings.cycle.current', { label: preview.current }) }}</p>
              <p class="mt-1 text-fg-muted">
                {{ t('settings.cycle.next', { date: preview.next }) }}
              </p>
            </template>
            <p v-else class="text-fg-muted">{{ t('settings.cycle.previewEmpty') }}</p>
          </div>

          <FormAlert v-if="cycleFormError" :message="cycleFormError" />

          <div class="flex justify-end">
            <AppButton type="submit" variant="primary" :loading="cycleSaving">
              {{ t('settings.cycle.save') }}
            </AppButton>
          </div>
        </form>
      </GlassCard>
      <RemindersCard />

      <NotificationsCard />

      <InstallAppCard />
    </div>
  </div>
</template>
