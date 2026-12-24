import { useQuery } from '@tanstack/vue-query'
import { api } from '@/shared/api/client'
import type { AppConfig, Me, MePatch, TelegramAuthPayload } from '@/shared/api/types'

export const authApi = {
  me: () => api<Me>('GET', '/me'),
  patchMe: (patch: MePatch) => api<Me>('PATCH', '/me', patch),
  setActiveGroup: (groupId: number) => api<Me>('PUT', '/me/active-group', { group_id: groupId }),
  telegram: (payload: TelegramAuthPayload) => api<Me>('POST', '/auth/telegram', payload),
  magic: (token: string) => api<Me>('POST', '/auth/magic', { token }),
  devLogin: (telegramId: number, name: string) =>
    api<Me>('POST', '/auth/dev-login', { telegram_id: telegramId, name }),
  logout: () => api<void>('POST', '/auth/logout'),
}

/** `GET /api/config` — static for the lifetime of the page. */
export function useAppConfig() {
  return useQuery({
    queryKey: ['config'],
    queryFn: () => api<AppConfig>('GET', '/config'),
    staleTime: Infinity,
  })
}
