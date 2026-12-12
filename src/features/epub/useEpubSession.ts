import { useState } from 'react'
import type { EpubBook } from '@/lib/bindings/EpubBook'
import { START, type Target } from './target'

/** Where the next chapter that mounts opens; set by whoever navigates. */
export type Want = { get: () => Target; set: (target: Target) => void }

export type EpubSession = {
  chapter: number
  setChapter: (chapter: number) => void
  want: Want
  attempt: number
  retry: () => void
}

const clamp = (chapter: number, total: number) => Math.min(total, Math.max(1, chapter))

function createWant(initial: Target): Want {
  let value = initial
  const set = (next: Target) => {
    value = next
  }
  return { get: () => value, set }
}

// The saved position, or the start; a chapter that no longer exists falls to the last.
function startOf({ chapters, position }: EpubBook): { chapter: number; target: Target } {
  if (position?.kind !== 'Chapter') return { chapter: 1, target: START }
  return { chapter: clamp(position.chapter, chapters.length), target: { kind: 'fraction', fraction: position.fraction } }
}

// Which chapter is open and where it opens; the reading position comes from `book`.
export function useEpubSession(book: EpubBook): EpubSession {
  const [start] = useState(() => startOf(book))
  const [want] = useState(() => createWant(start.target))
  const [chapter, setChapter] = useState(start.chapter)
  const [attempt, setAttempt] = useState(0)
  return { chapter, setChapter, want, attempt, retry: () => setAttempt((value) => value + 1) }
}
