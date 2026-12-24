import { afterEach, beforeEach, describe, expect, it, vi } from 'vitest'
import { api, ApiError, setUnauthorizedHandler } from '@/shared/api/client'
import { setLocale } from '@/shared/i18n'

function jsonResponse(status: number, body?: unknown): Response {
  return new Response(body === undefined ? null : JSON.stringify(body), {
    status,
    headers: { 'Content-Type': 'application/json' },
  })
}

describe('api client', () => {
  const fetchMock = vi.fn<typeof fetch>()

  beforeEach(() => {
    vi.stubGlobal('fetch', fetchMock)
  })

  afterEach(() => {
    fetchMock.mockReset()
    vi.unstubAllGlobals()
    setUnauthorizedHandler(null)
  })

  it('calls the unauthorized handler on 401 and throws ApiError', async () => {
    const handler = vi.fn()
    setUnauthorizedHandler(handler)
    fetchMock.mockResolvedValue(
      jsonResponse(401, { error: 'unauthorized', message: 'Silakan login.' }),
    )

    const err = await api('GET', '/me').catch((e: unknown) => e)

    expect(handler).toHaveBeenCalledTimes(1)
    expect(err).toBeInstanceOf(ApiError)
    expect((err as ApiError).status).toBe(401)
    expect((err as ApiError).code).toBe('unauthorized')
  })

  it('uses the server message for 422', async () => {
    fetchMock.mockResolvedValue(jsonResponse(422, { error: 'validation', message: 'X' }))

    const err = await api('POST', '/groups', { name: '' }).catch((e: unknown) => e)

    expect(err).toBeInstanceOf(ApiError)
    expect((err as ApiError).message).toBe('X')
    expect((err as ApiError).code).toBe('validation')
    expect((err as ApiError).status).toBe(422)
  })

  it('prefixes /api, includes credentials and sends a JSON body', async () => {
    fetchMock.mockResolvedValue(jsonResponse(200, { id: 1 }))

    const out = await api<{ id: number }>('PATCH', '/me', { display_name: 'A' })

    expect(out).toEqual({ id: 1 })
    const [url, init] = fetchMock.mock.calls[0]
    expect(url).toBe('/api/me')
    expect(init?.credentials).toBe('include')
    expect(init?.method).toBe('PATCH')
    expect(new Headers(init?.headers).get('Content-Type')).toBe('application/json')
    expect(init?.body).toBe('{"display_name":"A"}')
  })

  it('sends {} for a POST without payload (backend requires a JSON body)', async () => {
    fetchMock.mockResolvedValue(new Response(null, { status: 204 }))

    const out = await api('POST', '/auth/logout')

    expect(out).toBeUndefined()
    expect(fetchMock.mock.calls[0][1]?.body).toBe('{}')
  })

  it('does not send a body for GET', async () => {
    fetchMock.mockResolvedValue(jsonResponse(200, []))

    await api('GET', '/groups')

    expect(fetchMock.mock.calls[0][1]?.body).toBeUndefined()
  })

  it('falls back to a generic message for a non-JSON error', async () => {
    fetchMock.mockResolvedValue(new Response('Bad Gateway', { status: 502 }))

    const err = (await api('GET', '/me').catch((e: unknown) => e)) as ApiError

    expect(err.status).toBe(502)
    expect(err.code).toBe('internal')
    expect(err.message.length).toBeGreaterThan(0)
  })

  it('maps a network failure to status 0', async () => {
    fetchMock.mockRejectedValue(new TypeError('Failed to fetch'))

    const err = (await api('GET', '/me').catch((e: unknown) => e)) as ApiError

    expect(err).toBeInstanceOf(ApiError)
    expect(err.status).toBe(0)
    expect(err.code).toBe('network')
  })

  it('maps a malformed 2xx JSON body to ApiError internal', async () => {
    fetchMock.mockResolvedValue(new Response('<html>oops', { status: 200 }))

    const err = (await api('GET', '/me').catch((e: unknown) => e)) as ApiError

    expect(err).toBeInstanceOf(ApiError)
    expect(err.status).toBe(200)
    expect(err.code).toBe('internal')
    expect(err.message).toBe('Respons server tidak valid.')
  })

  it('sends Accept-Language with the current UI language', async () => {
    fetchMock.mockImplementation(async () => jsonResponse(200, {}))
    await api('GET', '/me')
    setLocale('en')
    await api('PATCH', '/me', { display_name: 'x' })

    const lang = (i: number) =>
      (fetchMock.mock.calls[i][1]?.headers as Record<string, string>)['Accept-Language']
    expect(lang(0)).toBe('id')
    expect(lang(1)).toBe('en')
  })

  it('localizes its own fallback messages', async () => {
    setLocale('en')
    fetchMock.mockRejectedValue(new TypeError('Failed to fetch'))
    const err = (await api('GET', '/me').catch((e: unknown) => e)) as ApiError
    expect(err.message).toBe("Can't connect to the server. Check your connection.")
  })
})
