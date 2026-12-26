import { useI18n } from 'vue-i18n'
import { onBeforeUnmount, ref } from 'vue'
import { authApi } from '../api'
import { useSessionStore } from '../store'
import { ApiError } from '@/shared/api/client'
import { useToast } from '@/shared/ui/useToast'

/**
 * Connects Telegram to the signed-in account: opens a one-time `t.me/<bot>?start=link_…` link and,
 * when the user comes back to the tab, picks up the connection.
 */
export function useTelegramConnect() {
  const session = useSessionStore()
  const toast = useToast()
  const { t } = useI18n()

  const opening = ref(false)
  /** The link was opened; waiting for the user to press Start in Telegram. */
  const waiting = ref(false)
  const error = ref<string | null>(null)

  async function connect() {
    error.value = null
    opening.value = true
    // Open the tab right away (inside the click) so it is not blocked as a popup.
    const tab = window.open('', '_blank')
    try {
      const { url } = await authApi.telegramLink()
      if (tab) tab.location.href = url
      else window.location.href = url
      waiting.value = true
    } catch (e) {
      tab?.close()
      error.value = e instanceof ApiError ? e.message : t('settings.telegram.failed')
    } finally {
      opening.value = false
    }
  }

  async function onFocus() {
    if (!waiting.value) return
    try {
      const me = await session.refresh()
      if (me?.telegram_linked) {
        waiting.value = false
        toast.success(t('settings.telegram.linked'))
      }
    } catch {
      // Signed out (account merged from the bot) or offline: the app handles it.
    }
  }
  window.addEventListener('focus', onFocus)
  onBeforeUnmount(() => window.removeEventListener('focus', onFocus))

  return { opening, waiting, error, connect }
}
