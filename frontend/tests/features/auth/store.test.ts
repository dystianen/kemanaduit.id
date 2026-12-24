import { createPinia, setActivePinia } from 'pinia'
import { afterEach, beforeEach, describe, expect, it } from 'vitest'
import { useSessionStore } from '@/features/auth/store'
import { queryClient } from '@/shared/api/queryClient'
import type { Me } from '@/shared/api/types'

const me: Me = {
  id: 7,
  display_name: 'Budi',
  telegram_username: null,
  timezone: 'Asia/Jakarta',
  period_start_day: 1,
  active_group_id: 1,
  groups: [],
}

describe('session store clear()', () => {
  beforeEach(() => setActivePinia(createPinia()))
  afterEach(() => queryClient.clear())

  it('keeps public cached data when no user was ever loaded (guest 401 on a public page)', () => {
    queryClient.setQueryData(['invite', 'tok'], { group_name: 'Keluarga' })
    useSessionStore().clear()
    expect(queryClient.getQueryData(['invite', 'tok'])).toEqual({ group_name: 'Keluarga' })
  })

  it("drops the cache once a user's data may be in it", () => {
    const session = useSessionStore()
    session.setMe(me)
    queryClient.setQueryData(['groups'], [{ id: 1 }])
    session.clear()
    expect(queryClient.getQueryData(['groups'])).toBeUndefined()
  })
})
