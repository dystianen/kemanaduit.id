import { currentLocale, t } from '@/shared/i18n'

export class ApiError extends Error {
  status: number
  code: string

  constructor(status: number, code: string, message: string) {
    super(message)
    this.name = 'ApiError'
    this.status = status
    this.code = code
  }
}

type Handler = () => void
let onUnauthorized: Handler | null = null

/** Called on every 401 response (session expired / not logged in). */
export function setUnauthorizedHandler(fn: Handler | null): void {
  onUnauthorized = fn
}

const BODY_METHODS = new Set(['POST', 'PUT', 'PATCH'])

/** Appends a query string, skipping null/undefined/empty values. */
export function withQuery(
  path: string,
  params: Record<string, string | number | null | undefined>,
): string {
  const q = new URLSearchParams()
  for (const [k, v] of Object.entries(params)) {
    if (v !== null && v !== undefined && v !== '') q.set(k, String(v))
  }
  const s = q.toString()
  return s ? `${path}?${s}` : path
}

function fallbackMessage(status: number): string {
  if (status === 401) return t('errors.sessionExpired')
  if (status === 404) return t('errors.notFound')
  if (status >= 500) return t('errors.server')
  return t('errors.requestFailed')
}

/**
 * Sends `/api{path}` with the session cookie and turns a non-2xx answer into an `ApiError`
 * (server `message` when the body is the JSON error format).
 */
async function send(
  method: string,
  path: string,
  body: unknown,
  accept: string,
): Promise<Response> {
  const m = method.toUpperCase()
  // The server localizes error messages (session user's language, else Accept-Language).
  const headers: Record<string, string> = { Accept: accept, 'Accept-Language': currentLocale() }
  const init: RequestInit = { method: m, credentials: 'include', headers }
  if (BODY_METHODS.has(m)) {
    headers['Content-Type'] = 'application/json'
    init.body = JSON.stringify(body ?? {})
  }

  let res: Response
  try {
    res = await fetch(`/api${path}`, init)
  } catch {
    throw new ApiError(0, 'network', t('errors.network'))
  }

  if (res.status === 401) onUnauthorized?.()

  if (!res.ok) {
    let code = res.status === 401 ? 'unauthorized' : 'internal'
    let message = fallbackMessage(res.status)
    try {
      const data = (await res.json()) as { error?: unknown; message?: unknown }
      if (typeof data.error === 'string') code = data.error
      if (typeof data.message === 'string' && data.message) message = data.message
    } catch {
      // Non-JSON error body (proxy error page etc.): keep the fallback.
    }
    throw new ApiError(res.status, code, message)
  }
  return res
}

/**
 * JSON request to `/api{path}` with the session cookie.
 * POST/PUT/PATCH always send a JSON body (`{}` when none) — the backend answers 415 otherwise.
 */
export async function api<T>(method: string, path: string, body?: unknown): Promise<T> {
  const res = await send(method, path, body, 'application/json')
  if (res.status === 204) return undefined as T
  const text = await res.text()
  if (!text) return undefined as T
  try {
    return JSON.parse(text) as T
  } catch {
    throw new ApiError(res.status, 'internal', t('errors.invalidResponse'))
  }
}

export interface BlobResponse {
  blob: Blob
  /** Raw `Content-Disposition` header, if any. */
  disposition: string | null
}

/** GET a binary file (e.g. an export) from `/api{path}`; errors behave like `api()`. */
export async function apiBlob(path: string, accept = '*/*'): Promise<BlobResponse> {
  const res = await send('GET', path, undefined, `${accept}, application/json;q=0.5`)
  return { blob: await res.blob(), disposition: res.headers.get('Content-Disposition') }
}
