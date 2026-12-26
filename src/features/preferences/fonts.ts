// The fonts the user chose (Design/specs/01-tokens.md, "Fontes escolhidas pelo
// usuário"): two custom properties on the root element, which the font stacks of
// styles.css start with. Without one, the stack is Folio's default.
import type { Preferences } from '@/lib/bindings/Preferences'
import { listFonts } from './api'

export type FontChoices = Pick<Preferences, 'interface_font' | 'reading_font'>

const VARIABLES = { interface_font: '--font-interface', reading_font: '--font-reading' } as const

const listeners = new Set<() => void>()
const beforeListeners = new Set<() => void>()

/** A family name as CSS writes it. */
export const quoted = (family: string) => `"${family.replace(/["\\]/g, '\\$&')}"`

function setVariable(name: string, family: string | null) {
  const { style } = document.documentElement
  if (family === null) style.removeProperty(name)
  else style.setProperty(name, quoted(family))
}

/**
 * Calls `change` before the variables are touched, while the screen still shows
 * the old fonts.
 */
export function subscribeBeforeFontChange(change: () => void) {
  beforeListeners.add(change)
  return () => void beforeListeners.delete(change)
}

/** Applies the fonts that `choices` holds; `null` goes back to the default. */
export function applyFonts(choices: Partial<FontChoices>) {
  beforeListeners.forEach((change) => change())
  for (const key of ['interface_font', 'reading_font'] as const) {
    const family = choices[key]
    if (family !== undefined) setVariable(VARIABLES[key], family)
  }
  listeners.forEach((change) => change())
}

// Only when the variable still holds it: a font chosen meanwhile stays.
function removeMissing(name: string, stored: string | null, installed: string[]) {
  if (stored === null || installed.includes(stored)) return
  if (document.documentElement.style.getPropertyValue(name) === quoted(stored)) setVariable(name, null)
}

/**
 * Takes a stored font that left the system off the root element, so the stack
 * falls to the default: WebKitGTK answers an unknown name with a font of its
 * own and never reaches the next one. The preference stays stored. An empty or
 * failed list means "unknown", and nothing changes.
 */
export async function dropMissingFonts(stored: FontChoices) {
  if (stored.interface_font === null && stored.reading_font === null) return
  const installed = await listFonts().catch(() => [])
  if (installed.length === 0) return
  beforeListeners.forEach((change) => change())
  removeMissing(VARIABLES.interface_font, stored.interface_font, installed)
  removeMissing(VARIABLES.reading_font, stored.reading_font, installed)
  listeners.forEach((change) => change())
}

/** The interface family in use, as CSS writes it; empty with the default one. */
export const chosenInterfaceFont = () => document.documentElement.style.getPropertyValue(VARIABLES.interface_font)

/** Both families in use: what text is drawn in, not what is stored. */
export function fontsInUse() {
  const { style } = document.documentElement
  return `${style.getPropertyValue(VARIABLES.interface_font)}|${style.getPropertyValue(VARIABLES.reading_font)}`
}

/** Calls `change` when the fonts are changed. */
export function subscribeFontChoices(change: () => void) {
  listeners.add(change)
  return () => void listeners.delete(change)
}
