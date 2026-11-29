/** What the Android back button undoes (Design/specs/12-android.md, "Voltar do sistema"). */
export type BackStep = 'dismiss' | 'closeDrawer' | 'home' | null

export type BackState = {
  /** A menu, sheet or dialog is open: Esc closes it. */
  layerOpen: boolean
  drawerOpen: boolean
  /** The Home shows: no document, inbox or list of recents. */
  atHome: boolean
}

// One step per press, the most recent first. Null leaves the press to Android,
// which sends the app to the background.
export function backStep({ layerOpen, drawerOpen, atHome }: BackState): BackStep {
  if (layerOpen) return 'dismiss'
  if (drawerOpen) return 'closeDrawer'
  if (!atHome) return 'home'
  return null
}
