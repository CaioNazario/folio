import { onBackButtonPress } from '@tauri-apps/api/app'
import { useEffect, useRef } from 'react'
import { useShownInBody } from '@/lib/useShownInBody'
import { type BackState, type BackStep, backStep } from './backStep'

/** Menus, sheets and dialogs: Radix portals them into the body. */
const LAYER = '[role="dialog"], [role="menu"]'

const layerShown = () => document.querySelector(LAYER) !== null

type BackActions = { closeDrawer: () => void; exitFullscreen: () => void; goHome: () => void }

function run(step: BackStep, { closeDrawer, exitFullscreen, goHome }: BackActions) {
  if (step === 'dismiss') document.dispatchEvent(new KeyboardEvent('keydown', { key: 'Escape', bubbles: true, cancelable: true }))
  if (step === 'closeDrawer') closeDrawer()
  if (step === 'exitFullscreen') exitFullscreen()
  if (step === 'home') goHome()
}

// The Android back button (Design/specs/12-android.md, "Voltar do sistema").
// The app only takes the press while it has a step to undo: with none, the
// listener is gone and Android handles it.
export function useAndroidBack(enabled: boolean, state: Omit<BackState, 'layerOpen'>, actions: BackActions) {
  const step = backStep({ ...state, layerOpen: useShownInBody(enabled, layerShown) })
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
