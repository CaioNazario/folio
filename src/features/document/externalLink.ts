// An external address cut around its host, so the dialog can highlight the
// part that decides where the link really goes.
export type UrlParts = { before: string; host: string; after: string }

export function splitHost(url: string): UrlParts {
  const whole = { before: url, host: '', after: '' }
  const host = hostOf(url)
  const at = host === '' ? -1 : url.toLowerCase().indexOf(host)
  if (at < 0) return whole
  return { before: url.slice(0, at), host: url.slice(at, at + host.length), after: url.slice(at + host.length) }
}

function hostOf(url: string): string {
  try {
    return new URL(url).host.toLowerCase()
  } catch {
    return ''
  }
}
