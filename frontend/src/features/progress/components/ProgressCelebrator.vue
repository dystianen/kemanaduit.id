<script setup lang="ts">
import { watch } from 'vue'
import { useI18n } from 'vue-i18n'
import { useToast } from '@/shared/ui/useToast'
import { useProgress } from '../api'
import { celebrations, titleKey, type Seen } from '../lib'

/** Toasts a level-up or a streak milestone, wherever in the app it happened. */
const props = defineProps<{ userId: number }>()
const { t } = useI18n()
const toast = useToast()
const progress = useProgress()

const storageKey = () => `kemanaduit.progress.${props.userId}`

function readSeen(): Seen | null {
  try {
    const raw = localStorage.getItem(storageKey())
    return raw ? (JSON.parse(raw) as Seen) : null
  } catch {
    return null
  }
}

watch(
  () => progress.data.value,
  (p) => {
    if (!p) return
    const now: Seen = { level: p.level, streak: p.streak }
    for (const c of celebrations(readSeen(), now)) {
      toast.show(
        c.kind === 'level'
          ? t('progress.levelUp', {
              level: c.level,
              title: t(`progress.titles.${titleKey(c.level)}`),
            })
          : t('progress.milestone', { n: c.days }),
        'success',
        6000,
      )
    }
    try {
      localStorage.setItem(storageKey(), JSON.stringify(now))
    } catch {
      // Private mode: no celebrations, nothing else breaks.
    }
  },
  { immediate: true },
)
</script>

<template>
  <span hidden />
</template>
