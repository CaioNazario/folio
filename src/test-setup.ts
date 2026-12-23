import '@testing-library/jest-dom/vitest'
import { clearMocks } from '@tauri-apps/api/mocks'
import { cleanup, configure } from '@testing-library/react'
import { afterEach } from 'vitest'
import { initI18n } from '@/lib/i18n'

// Tests that mount the whole app can take more than the default 1 s to show an
// element when the machine is loaded.
configure({ asyncUtilTimeout: 5000 })

// Vitest globals are off, so Testing Library cannot register its own cleanup.
// Unmounting stops event listeners asynchronously: let that settle before the
// IPC mocks go away.
afterEach(async () => {
  cleanup()
  await new Promise((resolve) => setTimeout(resolve, 0))
  clearMocks()
})

// Component tests run in Portuguese (Design/specs/11-i18n.md).
initI18n('pt-BR')
