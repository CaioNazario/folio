import type { TocEntry } from '@/lib/bindings/TocEntry'

function flatten(entries: TocEntry[]): TocEntry[] {
  return entries.flatMap((entry) => [entry, ...flatten(entry.children)])
}

// The last entry whose chapter is the current one or before it (Design/specs/17-epub.md, "Sumário").
export function currentEntry(toc: TocEntry[], chapter: number): TocEntry | null {
  const reached = flatten(toc).filter((entry) => entry.chapter !== null && entry.chapter <= chapter)
  return reached.at(-1) ?? null
}

// The label of the first entry that leads to `chapter`, if the table of contents has one.
export function labelOf(toc: TocEntry[], chapter: number): string | null {
  const entry = flatten(toc).find((candidate) => candidate.chapter === chapter)
  return entry?.label.trim() || null
}
