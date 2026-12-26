import { computed, ref } from 'vue'
import { useAppConfig } from '@/features/auth/api'
import { useSessionStore } from '@/features/auth/store'
import { useCategories } from '@/features/categories/api'
import { useRecurring } from '@/features/recurring/api'
import { useWallets } from '@/features/wallets/api'

/** Setup guide steps, in order. `telegram` is left out when the server has no bot. */
export type SetupStep = 'telegram' | 'cycle' | 'wallets' | 'budgets' | 'recurring'
export const SETUP_STEPS: readonly SetupStep[] = [
  'telegram',
  'cycle',
  'wallets',
  'budgets',
  'recurring',
]

const HIDE_KEY = 'kd:setup-checklist-hidden'

function readHidden(): boolean {
  try {
    return localStorage.getItem(HIDE_KEY) === '1'
  } catch {
    return false
  }
}
const hidden = ref(readHidden())

/**
 * What a new account has set up so far, read from its own data. Drives the setup guide's
 * check marks and the Overview checklist that stays until everything is done (or hidden).
 * The pay-day cycle can't be told apart from the default, so it never shows as "to do".
 */
export function useSetupChecklist() {
  const session = useSessionStore()
  const config = useAppConfig()
  const gid = computed(() => session.activeGroup?.id)
  const wallets = useWallets(gid)
  const categories = useCategories(gid)
  const recurring = useRecurring(gid)

  const hasBot = computed(() => !!config.data.value?.bot_username)
  /** The step list depends on the server config (is there a bot?). */
  const ready = computed(() => config.data.value != null || config.isError.value)
  const steps = computed<SetupStep[]>(() =>
    SETUP_STEPS.filter((s) => s !== 'telegram' || hasBot.value),
  )

  const loaded = computed(
    () =>
      wallets.data.value != null && categories.data.value != null && recurring.data.value != null,
  )
  const done = computed<Record<SetupStep, boolean>>(() => {
    const w = wallets.data.value ?? []
    return {
      telegram: !!session.me?.telegram_linked,
      cycle: true,
      // More than the default wallet, or a starting balance filled in.
      wallets: w.length > 1 || w.some((x) => x.initial_balance !== 0),
      budgets: (categories.data.value ?? []).some((c) => c.monthly_budget != null),
      recurring: (recurring.data.value ?? []).length > 0,
    }
  })
  /** Steps shown on the Overview checklist (the cycle has nothing to check). */
  const items = computed(() => steps.value.filter((s) => s !== 'cycle'))
  const doneCount = computed(() => items.value.filter((s) => done.value[s]).length)
  // Also shown before the guide was finished: someone who never reached it (an old cached app
  // at sign-up) or left it halfway still gets a way back from the Overview.
  const visible = computed(
    () => loaded.value && !hidden.value && doneCount.value < items.value.length,
  )

  function hide() {
    hidden.value = true
    try {
      localStorage.setItem(HIDE_KEY, '1')
    } catch {
      // Storage disabled: hidden for this visit only.
    }
  }

  return { ready, steps, items, done, doneCount, visible, hide }
}
