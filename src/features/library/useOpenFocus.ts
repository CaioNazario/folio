import { useDrawer } from '@/components/ui/drawer-context'
import { isAndroid } from '@/lib/platform'

/**
 * Where the focus goes when the menu of a filter opens. On touch the panel
 * takes it: a field would open the keyboard of a phone or a tablet. Otherwise
 * a group of radios starts at the checked one.
 */
export function useOpenFocus() {
  const touch = useDrawer().enabled || isAndroid()
  return (event: Event) => {
    const panel = event.currentTarget as HTMLElement
    const target = touch ? panel : panel.querySelector<HTMLElement>('input[type=radio]:checked')
    if (!target) return
    event.preventDefault()
    target.focus()
  }
}
