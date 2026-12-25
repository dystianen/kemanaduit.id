/** Google Identity Services ("Sign in with Google"), loaded on demand. */

interface CredentialResponse {
  credential: string
}

interface GoogleId {
  initialize(options: {
    client_id: string
    callback: (r: CredentialResponse) => void
    ux_mode?: 'popup'
    auto_select?: boolean
    cancel_on_tap_outside?: boolean
  }): void
  renderButton(el: HTMLElement, options: Record<string, unknown>): void
}

declare global {
  interface Window {
    google?: { accounts: { id: GoogleId } }
  }
}

const SRC = 'https://accounts.google.com/gsi/client'
let loading: Promise<GoogleId> | null = null

export function loadGoogleIdentity(): Promise<GoogleId> {
  if (window.google?.accounts?.id) return Promise.resolve(window.google.accounts.id)
  loading ??= new Promise<GoogleId>((resolve, reject) => {
    const script = document.createElement('script')
    script.src = SRC
    script.async = true
    script.onload = () => {
      const id = window.google?.accounts?.id
      if (id) resolve(id)
      else reject(new Error('Google Identity Services did not load'))
    }
    script.onerror = () => {
      loading = null
      script.remove()
      reject(new Error('Google Identity Services did not load'))
    }
    document.head.appendChild(script)
  })
  return loading
}
