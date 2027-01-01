import { mockIPC } from '@tauri-apps/api/mocks'
import { render } from '@testing-library/react'
import type { ReactElement } from 'react'
import { vi } from 'vitest'
import { ToastProvider, ToastViewport } from '@/components/ui/toast'
import { DEFAULT_PREFERENCES } from '@/features/preferences/api'
import { PreferencesProvider } from '@/features/preferences/components/PreferencesProvider'

type Commands = Record<string, (args: unknown) => unknown>
type Size = { width: number; height: number }

// Records every invoke() and answers it from `commands` (null when absent).
// Events are mocked too: emit() from @tauri-apps/api/event reaches listen().
export function mockCommands(commands: Commands = {}) {
  const calls: { cmd: string; args: unknown }[] = []
  mockIPC(
    (cmd, args) => {
      calls.push({ cmd, args })
      return commands[cmd] ? commands[cmd](args) : null
    },
    { shouldMockEvents: true },
  )
  return calls
}

// Renders inside the app providers, with the default preferences.
export function renderWithProviders(ui: ReactElement) {
  return render(
    <ToastProvider>
      <PreferencesProvider initial={DEFAULT_PREFERENCES}>
        {ui}
        <ToastViewport />
      </PreferencesProvider>
    </ToastProvider>,
  )
}

// Stubs what a display measures and loads: every ResizeObserver reports `size`
// as soon as it observes, and resize() reports a new size to the last one
// created; blob URLs are the fake 'blob:folio-image'. Call it in beforeEach.
export function stubStage(size: Size) {
  let report: ((next: Size) => void) | undefined
  vi.stubGlobal(
    'ResizeObserver',
    class {
      callback: ResizeObserverCallback
      constructor(callback: ResizeObserverCallback) {
        this.callback = callback
        report = (next) => this.notify(next)
      }
      notify(next: Size) {
        this.callback([{ contentRect: next } as ResizeObserverEntry], this as unknown as ResizeObserver)
      }
      observe() {
        this.notify(size)
      }
      disconnect() {}
    },
  )
  const urls = { createObjectURL: vi.fn(() => 'blob:folio-image'), revokeObjectURL: vi.fn() }
  Object.assign(URL, urls)
  return { resize: (next: Size) => report?.(next), ...urls }
}

// Every observer says `near` as it starts watching; views[i] moves cover i.
export function stubIntersection(near: boolean) {
  const views: ((near: boolean) => void)[] = []
  vi.stubGlobal(
    'IntersectionObserver',
    class {
      report: (near: boolean) => void
      constructor(callback: IntersectionObserverCallback) {
        this.report = (next) => callback([{ isIntersecting: next } as IntersectionObserverEntry], this as never)
      }
      observe() {
        views.push(this.report)
        this.report(near)
      }
      disconnect() {}
    },
  )
  return views
}

