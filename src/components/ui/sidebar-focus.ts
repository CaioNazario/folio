import { createContext, type RefObject, useCallback, useContext, useEffect, useRef } from 'react'

// The focus around the sidebar, column and drawer alike (Design/specs/02-layout.md,
// "Recolher a sidebar"; 12-android.md, "Gaveta"): into the panel when it opens
// over the content, back to the view's button when it leaves with the focus.

/** True while the focus is owed to the next view button that mounts. */
export const OwedFocusContext = createContext<RefObject<boolean>>({ current: false })

/** Marks the button of a view header that brings the sidebar. */
export const VIEW_BUTTON = { 'data-sidebar-button': 'view' }
/** Marks the button of the sidebar that collapses it. */
export const COLLAPSE_BUTTON = { 'data-sidebar-button': 'collapse' }

const find = (scope: ParentNode, button: typeof VIEW_BUTTON) =>
  scope.querySelector<HTMLElement>(`[data-sidebar-button="${button['data-sidebar-button']}"]`)

/** Ref of a view button: the focus on it survives the change of view. */
export function useViewButton() {
  const owedRef = useContext(OwedFocusContext)
  return useCallback(
    (node: HTMLButtonElement | null) => {
      if (!node) return
      if (owedRef.current && document.activeElement === document.body) node.focus({ preventScroll: true })
      owedRef.current = false
      return () => {
        owedRef.current = document.activeElement === node
      }
    },
    [owedRef],
  )
}

type PanelState = {
  open: boolean
  /** Over the content, where it takes the focus. */
  modal: boolean
  /** Set when a button, not a key or the window, asked for the change. */
  pressedRef?: RefObject<boolean>
}

type Change = {
  node: HTMLElement
  was: PanelState
  now: PanelState
  byButton: boolean
  /** The focus was on a view button that the sidebar took away. */
  orphaned: boolean
  openerRef: RefObject<Element | null>
  owedRef: RefObject<boolean>
}

// Whoever opened the panel, while still on screen; otherwise the view's button.
function giveBack({ node, openerRef, owedRef }: Change) {
  const opener = openerRef.current
  const stays = opener instanceof HTMLElement && opener !== document.body && opener.isConnected && !node.contains(opener)
  const target = stays ? opener : find(document, VIEW_BUTTON)
  if (!target) owedRef.current = true
  target?.focus({ preventScroll: true })
  openerRef.current = null
}

function moveFocus(change: Change) {
  const { node, was, now, byButton, orphaned, openerRef } = change
  // Widened while open: it is no longer over the content that opened it.
  if (now.open && !now.modal) openerRef.current = null
  if (now.modal && !was.modal) {
    openerRef.current = document.activeElement
    return node.focus()
  }
  if (now.open && !was.open && (byButton || orphaned)) return find(node, COLLAPSE_BUTTON)?.focus({ preventScroll: true })
  if (now.open || !was.open) return
  const lost = was.modal && document.activeElement === document.body
  if (byButton || lost || node.contains(document.activeElement)) giveBack(change)
}

// Whether a button asked for this change; read once.
function takePress(pressedRef?: RefObject<boolean>) {
  const byButton = pressedRef?.current ?? false
  if (pressedRef) pressedRef.current = false
  return byButton
}

/** Ref of the sidebar panel, which moves the focus as it opens and closes. */
export function useSidebarFocus({ open, modal, pressedRef }: PanelState) {
  const panel = useRef<HTMLDivElement>(null)
  const openerRef = useRef<Element | null>(null)
  const lastRef = useRef<PanelState>({ open, modal })
  const owedRef = useContext(OwedFocusContext)
  useEffect(() => {
    const was = lastRef.current
    lastRef.current = { open, modal }
    const byButton = takePress(pressedRef)
    const orphaned = open && owedRef.current
    if (open) owedRef.current = false
    if (panel.current) moveFocus({ node: panel.current, was, now: { open, modal }, byButton, orphaned, openerRef, owedRef })
  }, [open, modal, pressedRef, owedRef])
  return panel
}
