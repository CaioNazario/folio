export type BookLink =
  | { kind: 'chapter'; chapter: number; anchor: string | null }
  | { kind: 'anchor'; anchor: string }
  | { kind: 'external'; href: string }

const decode = (value: string) => {
  try {
    return decodeURIComponent(value)
  } catch {
    return value
  }
}

// `folio-epub:<chapter>#<anchor>` leads to a chapter of the book; `#anchor`
// to a point of this one; anything else goes to the core's link flow
// (specs/14-epub.md, "Capítulos").
export function parseBookLink(href: string): BookLink {
  const chapter = /^folio-epub:(\d+)(?:#(.*))?$/.exec(href)
  if (chapter) return { kind: 'chapter', chapter: Number(chapter[1]), anchor: chapter[2] ? decode(chapter[2]) : null }
  if (href.startsWith('#')) return { kind: 'anchor', anchor: decode(href.slice(1)) }
  return { kind: 'external', href }
}
