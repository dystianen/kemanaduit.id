import { beforeEach } from 'vitest'
import { installI18n } from './helpers/i18n'

// Every test starts in Indonesian with no stored language preference.
beforeEach(() => {
  try {
    localStorage.clear()
  } catch {
    // jsdom without storage: nothing to clear.
  }
  installI18n('id')
})
