<script setup lang="ts">
import { AtSign, LogOut } from 'lucide-vue-next'
import { computed, ref, watch } from 'vue'
import { useRouter } from 'vue-router'
import { authApi } from '@/features/auth/api'
import { useSessionStore } from '@/features/auth/store'
import { ApiError } from '@/shared/api/client'
import type { Me, MePatch } from '@/shared/api/types'
import {
  addDays,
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

const session = useSessionStore()
const router = useRouter()
const toast = useToast()

const OTHER = '__other__'
const ZONES = ['Asia/Jakarta', 'Asia/Makassar', 'Asia/Jayapura']
const zoneOptions = [
  { value: 'Asia/Jakarta', label: 'WIB — Asia/Jakarta' },
  { value: 'Asia/Makassar', label: 'WITA — Asia/Makassar' },
  { value: 'Asia/Jayapura', label: 'WIT — Asia/Jayapura' },
  { value: OTHER, label: 'Lainnya…' },
]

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
  zone.value = ZONES.includes(m.timezone) ? m.timezone : OTHER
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

const timezone = computed(() => (zone.value === OTHER ? otherZone.value.trim() : zone.value))

function validate(): MePatch | null {
  const n = name.value.trim()
  const len = [...n].length
  nameError.value =
    len === 0 ? 'Nama tampilan wajib diisi.' : len > 64 ? 'Maksimal 64 karakter.' : null
  zoneError.value = timezone.value ? null : 'Isi zona waktu, mis. Asia/Singapore.'
  if (nameError.value || zoneError.value) return null
  return { display_name: n, timezone: timezone.value }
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
    toast.success('Pengaturan disimpan.')
  } catch (e) {
    error.value = e instanceof ApiError ? e.message : 'Gagal menyimpan. Coba lagi.'
    if (!(e instanceof ApiError && e.status === 422)) toast.error(error.value)
  } finally {
    saving.value = false
  }
}

// --- Siklus bulanan (payday cutoff) ---
const PRESETS = [
  { value: 1, label: 'Tanggal 1' },
  { value: 25, label: 'Tanggal 25' },
  { value: 31, label: 'Akhir bulan' },
]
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
  const t = String(customText.value).trim()
  const n = Number(t)
  if (t !== '' && Number.isInteger(n) && n >= 1 && n <= 31) {
    cycleDay.value = n
    cycleError.value = null
  } else {
    cycleError.value = 'Isi angka 1 sampai 31.'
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
    toast.success('Siklus bulanan disimpan.')
  } catch (e) {
    cycleFormError.value = e instanceof ApiError ? e.message : 'Gagal menyimpan. Coba lagi.'
    if (!(e instanceof ApiError && e.status === 422)) toast.error(cycleFormError.value)
  } finally {
    cycleSaving.value = false
  }
}

const loggingOut = ref(false)
async function logout() {
  loggingOut.value = true
  try {
    await session.logout()
  } catch {
    toast.error('Gagal keluar dari server, sesi lokal sudah dihapus.')
  } finally {
    loggingOut.value = false
  }
  await router.replace({ name: 'login' })
}
</script>

<template>
  <div class="stagger grid items-start gap-5 lg:grid-cols-[minmax(0,7fr)_minmax(0,5fr)]">
    <GlassCard as="section" padding="none" class="p-5 md:p-8" aria-labelledby="profile-heading">
      <h2 id="profile-heading" class="text-xl text-fg">Profil</h2>
      <p class="mt-1 text-sm text-fg-muted">Nama dan preferensi laporan untuk akunmu.</p>

      <form
        class="mt-6 flex flex-col gap-5"
        data-test="settings-form"
        novalidate
        @submit.prevent="save"
      >
        <AppInput
          v-model="name"
          label="Nama Tampilan"
          data-test="settings-name"
          maxlength="64"
          autocomplete="name"
          :error="nameError"
        />

        <div class="flex flex-col gap-3">
          <AppSelect
            v-model="zone"
            label="Zona Waktu"
            data-test="settings-zone"
            :options="zoneOptions"
          />
          <AppInput
            v-if="zone === OTHER"
            v-model="otherZone"
            label="Zona waktu lain"
            data-test="settings-zone-other"
            placeholder="mis. Asia/Singapore"
            autocomplete="off"
            autocapitalize="off"
            spellcheck="false"
            hint="Nama zona IANA, mis. Asia/Singapore atau Europe/Amsterdam."
            :error="zoneError"
          />
        </div>

        <FormAlert v-if="error" :message="error" />

        <div class="flex justify-end">
          <AppButton type="submit" variant="primary" :loading="saving">Simpan</AppButton>
        </div>
      </form>
    </GlassCard>

    <div class="flex flex-col gap-5">
      <GlassCard as="section" padding="none" class="p-5 md:p-6" aria-labelledby="cycle-heading">
        <h2 id="cycle-heading" class="text-xl text-fg">Siklus bulanan</h2>
        <p class="mt-1 text-sm text-fg-muted">
          Ringkasan 'bulan ini' di dashboard, bot, dan ekspor dimulai dari tanggal ini. Cocok diisi
          tanggal gajian.
        </p>

        <form
          class="mt-5 flex flex-col gap-4"
          data-test="cycle-form"
          novalidate
          @submit.prevent="saveCycle"
        >
          <div class="flex flex-wrap gap-2" role="group" aria-label="Tanggal mulai siklus">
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
              {{ p.label }}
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
              Lainnya…
            </button>
          </div>

          <AppInput
            v-if="customOpen"
            v-model="customText"
            class="sm:max-w-48"
            label="Tanggal (1–31)"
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
              <p class="text-fg">Periode berjalan: {{ preview.current }}</p>
              <p class="mt-1 text-fg-muted">Periode berikutnya mulai: {{ preview.next }}</p>
            </template>
            <p v-else class="text-fg-muted">Isi tanggal 1–31 untuk melihat pratinjau.</p>
          </div>

          <FormAlert v-if="cycleFormError" :message="cycleFormError" />

          <div class="flex justify-end">
            <AppButton type="submit" variant="primary" :loading="cycleSaving">
              Simpan siklus
            </AppButton>
          </div>
        </form>
      </GlassCard>

      <GlassCard as="section" padding="none" class="p-5 md:p-6" aria-labelledby="linked-heading">
        <h2 id="linked-heading" class="text-xl text-fg">Akun Terhubung</h2>
        <div
          class="mt-4 flex items-center gap-3 rounded-inner border border-glass-border bg-glass px-4 py-3"
        >
          <span
            class="grid size-10 shrink-0 place-items-center rounded-full bg-accent/15 text-accent"
            aria-hidden="true"
          >
            <AtSign :size="18" :stroke-width="1.75" />
          </span>
          <div class="min-w-0">
            <p class="text-xs text-fg-subtle">Telegram</p>
            <p class="truncate text-[15px] font-semibold text-fg" data-test="settings-telegram">
              {{
                session.me?.telegram_username
                  ? `@${session.me.telegram_username}`
                  : 'Belum terhubung'
              }}
            </p>
          </div>
        </div>
      </GlassCard>

      <InstallAppCard />

      <GlassCard as="section" padding="none" class="p-5 md:p-6" aria-labelledby="session-heading">
        <h2 id="session-heading" class="text-xl text-fg">Sesi</h2>
        <p class="mt-1 text-sm text-fg-muted">Keluar dari dashboard di perangkat ini.</p>
        <AppButton class="mt-4" variant="danger" :loading="loggingOut" @click="logout">
          <LogOut :size="18" :stroke-width="1.75" aria-hidden="true" />
          Keluar
        </AppButton>
      </GlassCard>
    </div>
  </div>
</template>
