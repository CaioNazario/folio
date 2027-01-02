import { useSyncExternalStore } from 'react'

const never = () => false
const ignore = () => () => {}

// Menus, sheets and dialogs are portaled into the body: they come and go there.
function watchBody(onChange: () => void) {
  const observer = new MutationObserver(onChange)
  observer.observe(document.body, { childList: true })
  return () => observer.disconnect()
}

/** What `shown` says of the body, followed only while `enabled`. */
export function useShownInBody(enabled: boolean, shown: () => boolean): boolean {
  return useSyncExternalStore(enabled ? watchBody : ignore, enabled ? shown : never)
}
