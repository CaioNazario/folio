// A second barrier behind the CSP for what docx-preview renders: it builds
// HTML from the document with no sanitizer (specs/07-reader.md, "Segurança do
// webview"). Pure DOM work, so it runs on any tree.

const ACTIVE = 'script, iframe, frame, frameset, object, embed, applet, form, base, meta, link'
const ADDRESSES = ['href', 'xlink:href', 'src', 'action', 'formaction', 'background', 'poster']
const WEB_SCHEMES = ['http', 'https', 'mailto']
const IMAGE_SOURCE = /^(blob:|data:image\/)/i

// What the browser sees of an address: it ignores spaces and control
// characters, even inside the scheme.
function visible(value: string): string {
  return [...value].filter((char) => char.charCodeAt(0) > 32).join('')
}

function schemeOf(bare: string): string | null {
  return /^([a-z][a-z0-9+.-]*):/i.exec(bare)?.[1].toLowerCase() ?? null
}

function allowedAddress(name: string, value: string): boolean {
  const bare = visible(value)
  const scheme = schemeOf(bare)
  if (scheme === null || WEB_SCHEMES.includes(scheme)) return true
  return name === 'src' && IMAGE_SOURCE.test(bare)
}

// A url(...) that reaches only blob: and data: sources stays; any other is emptied.
function cleanUrl(whole: string, target: string): string {
  const bare = visible(target).replace(/^["']/, '')
  return /^(blob:|data:)/i.test(bare) ? whole : 'url()'
}

// url() and @import in CSS may only reach blob: and data: sources.
function cleanCss(css: string): string {
  return css
    .replace(/@import[^;{]*;?/gi, '')
    .replace(/url\(([^)]*)\)/gi, cleanUrl)
}

function cleanAttributes(element: Element) {
  for (const { name, value } of [...element.attributes]) {
    if (name.toLowerCase().startsWith('on')) element.removeAttribute(name)
    else if (ADDRESSES.includes(name.toLowerCase()) && !allowedAddress(name.toLowerCase(), value)) element.removeAttribute(name)
    else if (name.toLowerCase() === 'style') element.setAttribute(name, cleanCss(value))
  }
}

export function sanitizeRendered(root: Element) {
  root.querySelectorAll(ACTIVE).forEach((element) => element.remove())
  root.querySelectorAll('style').forEach((style) => (style.textContent = cleanCss(style.textContent ?? '')))
  root.querySelectorAll('*').forEach(cleanAttributes)
}
