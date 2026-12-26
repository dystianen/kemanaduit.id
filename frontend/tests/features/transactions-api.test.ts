import { QueryClient, VueQueryPlugin } from '@tanstack/vue-query'
import { mount } from '@vue/test-utils'
import { afterEach, describe, expect, it, vi } from 'vitest'
import { defineComponent, h } from 'vue'
import {
  useCreateTransaction,
  useDeleteTransaction,
  useRestoreTransaction,
} from '@/features/transactions/api'

describe('transaction mutations', () => {
  const fetchMock = vi.fn<typeof fetch>()

  afterEach(() => {
    fetchMock.mockReset()
    vi.unstubAllGlobals()
  })

  function setup() {
    vi.stubGlobal('fetch', fetchMock)
    const queryClient = new QueryClient()
    const spy = vi.spyOn(queryClient, 'invalidateQueries')
    let mutations!: {
      create: ReturnType<typeof useCreateTransaction>
      remove: ReturnType<typeof useDeleteTransaction>
      restore: ReturnType<typeof useRestoreTransaction>
    }
    mount(
      defineComponent({
        setup() {
          mutations = {
            create: useCreateTransaction(10),
            remove: useDeleteTransaction(10),
            restore: useRestoreTransaction(10),
          }
          return () => h('div')
        },
      }),
      { global: { plugins: [[VueQueryPlugin, { queryClient }]] } },
    )
    const keys = () => spy.mock.calls.map(([f]) => (typeof f === 'function' ? f() : f)?.queryKey)
    return { mutations, keys }
  }

  it('create invalidates transactions, overview, summary and wallets for the group', async () => {
    const { mutations, keys } = setup()
    fetchMock.mockImplementation(async () => new Response('{"id":1}', { status: 201 }))

    await mutations.create.mutateAsync({ kind: 'expense', amount: 18000, note: 'kopi' })

    expect(keys()).toEqual(
      expect.arrayContaining([
        ['transactions', 10],
        ['overview', 10],
        ['summary', 10],
        ['wallets', 10],
      ]),
    )
  })

  it('delete invalidates the same keys', async () => {
    const { mutations, keys } = setup()
    fetchMock.mockImplementation(async () => new Response(null, { status: 204 }))

    await mutations.remove.mutateAsync(5)

    expect(keys()).toEqual(
      expect.arrayContaining([
        ['overview', 10],
        ['summary', 10],
        ['wallets', 10],
      ]),
    )
  })

  it('restore posts to the restore endpoint and refreshes balances', async () => {
    const { mutations, keys } = setup()
    fetchMock.mockImplementation(async () => new Response('{"id":5}', { status: 200 }))

    await mutations.restore.mutateAsync(5)

    const [url, init] = fetchMock.mock.calls[0]
    expect(String(url)).toContain('/api/groups/10/transactions/5/restore')
    expect(init?.method).toBe('POST')
    expect(keys()).toEqual(
      expect.arrayContaining([
        ['overview', 10],
        ['wallets', 10],
      ]),
    )
  })
})
