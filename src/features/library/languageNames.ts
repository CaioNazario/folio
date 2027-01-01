function nameOf(names: Intl.DisplayNames, code: string) {
  try {
    return names.of(code)
  } catch {
    // The empty value and what a file declares are not always codes.
    return undefined
  }
}

/** The name of each language in the interface's own, by code; one without a name is left out. */
export function languageNames(codes: string[], language: string): Record<string, string> {
  const names = new Intl.DisplayNames([language], { type: 'language', fallback: 'none' })
  const named = codes.flatMap((code) => {
    const name = nameOf(names, code)
    return name ? [[code, name]] : []
  })
  return Object.fromEntries(named)
}
