import { type ReactNode, useContext, useMemo } from 'react'
import { ToastContext } from './toast-context'
import { useToastState } from './useToastState'

export function ToastProvider({ children }: { children: ReactNode }) {
  const { toast, show, dismiss } = useToastState()
  const value = useMemo(() => ({ toast, show, dismiss }), [toast, show, dismiss])
  return <ToastContext.Provider value={value}>{children}</ToastContext.Provider>
}

// Toast (Design/specs/06-components.md), anchored to the nearest positioned
// ancestor: the shell, so it is centred in the window. An action shows as a text button at the end.
// Centred by margins, not translate(-50%), which would blur an odd width.
export function ToastViewport() {
  const toast = useContext(ToastContext)?.toast
  return (
    <div role="status" aria-live="polite" className="contents">
      {toast && (
        <div data-tone={toast.tone} className="absolute inset-x-0 bottom-[26px] android:bottom-[calc(26px+env(safe-area-inset-bottom))] z-60 mx-auto flex w-fit max-w-[calc(100%-32px)] items-center gap-[11px] rounded-12 bg-link px-5 py-[11px] text-ui leading-[21px] font-semibold text-accent-tx shadow-pop">
          <span aria-hidden="true" className={`size-[7px] shrink-0 rounded-full ring-2 ring-accent-tx ${toast.tone === 'error' ? 'bg-danger' : 'bg-success'}`} />
          {toast.message}
          {toast.action && (
            <button
              type="button"
              onClick={toast.action.onClick}
              className="cursor-pointer rounded-8 underline outline-none focus-visible:outline-solid focus-visible:outline-2 focus-visible:outline-offset-2 focus-visible:outline-accent-tx"
            >
              {toast.action.label}
            </button>
          )}
        </div>
      )}
    </div>
  )
}
