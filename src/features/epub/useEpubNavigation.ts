import type { PageMove } from '@/features/document/pageScroll'
import { type BookLink, parseBookLink } from './bookLinks'
import { START, type Target } from './target'
import type { Edge, ChapterView } from './useChapterView'
import type { EpubSession } from './useEpubSession'

export type EpubNavigation = {
  /** Opens `chapter` (from 1) at `target`; the same chapter only moves inside it. */
  go: (chapter: number, target: Target) => void
  next: () => void
  previous: () => void
  turn: (move: PageMove) => void
  onLink: (href: string) => void
}

// Past the last page opens the next chapter's first; before the first, the
// previous chapter's last (Design/specs/17-epub.md, "Virada entre capítulos").
export function useEpubNavigation(session: EpubSession, view: ChapterView, total: number, external: (href: string) => void): EpubNavigation {
  const { chapter, setChapter, want } = session
  const go = (to: number, target: Target) => {
    if (to < 1 || to > total) return
    want.set(target)
    if (to === chapter) view.apply()
    else setChapter(to)
  }
  const cross = (edge: Edge | null) => edge && go(chapter + (edge === 'next' ? 1 : -1), edge === 'next' ? START : END)
  const onLink = (href: string) => followBookLink(parseBookLink(href), chapter, go, external)
  return { go, next: () => go(chapter + 1, START), previous: () => go(chapter - 1, END), turn: (move) => cross(view.move(move)), onLink }
}

const END: Target = { kind: 'end' }

function followBookLink(link: BookLink, chapter: number, go: EpubNavigation['go'], external: (href: string) => void) {
  if (link.kind === 'external') return external(link.href)
  const anchor: Target = link.anchor ? { kind: 'anchor', id: link.anchor } : START
  go(link.kind === 'chapter' ? link.chapter : chapter, anchor)
}
