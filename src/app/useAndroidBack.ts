import { onBackButtonPress } from '@tauri-apps/api/app'
import { useEffect, useRef, useSyncExternalStore } from 'react'
import { type BackState, type BackStep, backStep } from './backStep'

/** Menus, sheets and dialogs: Radix portals them into the body. */
const LAYER = '[role="dialog"], [role="menu"]'

const layerShown = () => document.querySelector(LAYER) !== null
const never = () => false

function watchBody(onChange: () => void) {
  const observer = new MutationObserver(onChange)
  observer.observe(document.body, { childList: true })
  return () => observer.disconnect()
}
const ignore = () => () => {}

// Whether a menu or dialog is open, watched only while `enabled`.
function useLayerOpen(enabled: boolean): boolean {
  return useSyncExternalStore(enabled ? watchBody : ignore, enabled ? layerShown : never)
}

type BackActions = { closeDrawer: () => void; exitFullscreen: () => void; goHome: () => void }

function run(step: BackStep, { closeDrawer, exitFullscreen, goHome }: BackActions) {
  if (step === 'dismiss') document.dispatchEvent(new KeyboardEvent('keydown', { key: 'Escape', bubbles: true }))
  if (step === 'closeDrawer') closeDrawer()
  if (step === 'exitFullscreen') exitFullscreen()
  if (step === 'home') goHome()
}

// The Android back button (Design/specs/12-android.md, "Voltar do sistema").
// The app only takes the press while it has a step to undo: with none, the
// listener is gone and Android handles it.
export function useAndroidBack(enabled: boolean, state: Omit<BackState, 'layerOpen'>, actions: BackActions) {
  const step = backStep({ ...state, layerOpen: useLayerOpen(enabled) })
  const press = useRef(() => {})
  useEffect(() => {
    press.current = () => run(step, actions)
  })
  const active = enabled && step !== null
  useEffect(() => {
    if (!active) return
    const listener = onBackButtonPress(() => press.current())
    return () => void listener.then((registered) => registered.unregister()).catch(() => {})
  }, [active])
}
