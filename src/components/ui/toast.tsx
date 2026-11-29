import { type ReactNode, useContext, useMemo } from 'react'
import { ToastContext } from './toast-context'
import { useToastState } from './useToastState'

export function ToastProvider({ children }: { children: ReactNode }) {
  const { toast, show, dismiss } = useToastState()
  const value = useMemo(() => ({ toast, show, dismiss }), [toast, show, dismiss])
  return <ToastContext.Provider value={value}>{children}</ToastContext.Provider>
}

// Toast (Design/specs/06-components.md), anchored to the nearest positioned
// ancestor: the main area. An action shows as a text button at the end.
// Centred by margins, not translate(-50%), which would blur an odd width.
export function ToastViewport() {
  const toast = useContext(ToastContext)?.toast
  return (
    <div role="status" aria-live="polite" className="contents">
      {toast && (
        <div data-tone={toast.tone} className="absolute inset-x-0 bottom-[26px] z-60 mx-auto flex w-fit max-w-[calc(100%-32px)] items-center gap-[11px] rounded-18 border border-bar bg-pop px-[14px] py-[10px] text-[12.5px] text-tx-2 shadow-pop">
          <span aria-hidden="true" className={`size-[7px] shrink-0 rounded-full ${toast.tone === 'error' ? 'bg-danger' : 'bg-success'}`} />
          {toast.message}
          {toast.action && (
            <button
              type="button"
              onClick={toast.action.onClick}
              className="cursor-pointer rounded-10 px-1.5 py-0.5 font-medium text-tx-1 outline-none hover:bg-hover-3 focus-visible:bg-hover-3"
            >
              {toast.action.label}
            </button>
          )}
        </div>
      )}
    </div>
  )
}
