export type FontRole = 'interface' | 'reading'

/** The Folio's own family of each role, as styles.css declares it. */
export const DEFAULT_FONTS: Record<FontRole, { name: string; family: string }> = {
  interface: { name: 'Cantarell', family: 'Cantarell' },
  reading: { name: 'Literata', family: 'Literata Variable' },
}

const VARIABLES: Record<FontRole, string> = { interface: '--font-interface', reading: '--font-reading' }

/** Puts the chosen family first in `--font-sans` or `--font-serif` (styles.css); `null` is the default. */
export function applyFont(role: FontRole, name: string | null) {
  const { style } = document.documentElement
  if (name === null) style.removeProperty(VARIABLES[role])
  else style.setProperty(VARIABLES[role], `"${name}"`)
}
