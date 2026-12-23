import type { ReactNode } from 'react'
import { useTranslation } from 'react-i18next'
import type { TocEntry } from '@/lib/bindings/TocEntry'
import { cn } from '@/lib/utils'
import type { Target } from '../target'
import { currentEntry } from '../toc'

type BookTocProps = { toc: TocEntry[]; chapter: number; onGo: (chapter: number, target: Target) => void }

const INDENT_PX = 14
const ROW = 'block w-full truncate rounded-8 px-2.5 py-1.5 text-left text-ui'

type RowProps = { entry: TocEntry; depth: number; current: boolean; onGo: BookTocProps['onGo'] }

function Row({ entry, depth, current, onGo }: RowProps) {
  const { t } = useTranslation()
  const { chapter, anchor } = entry
  const label = entry.label.trim() || t('epub.untitledChapter', { chapter: chapter ?? 0 })
  const style = { paddingLeft: depth * INDENT_PX + 10 }
  if (chapter === null) return <p style={style} className={cn(ROW, 'm-0 text-tx-8')}>{label}</p>
  const target: Target = anchor ? { kind: 'anchor', id: anchor } : { kind: 'fraction', fraction: 0 }
  return (
    <button
      type="button"
      title={label}
      style={style}
      aria-current={current ? 'location' : undefined}
      onClick={() => onGo(chapter, target)}
      className={cn(ROW, 'cursor-pointer text-tx-4 hover:bg-surf-2', current && 'bg-surf-2 font-semibold text-tx-1')}
    >
      {label}
    </button>
  )
}

// The table of contents as a list; an entry that leads nowhere only groups its children.
export function BookToc({ toc, chapter, onGo }: BookTocProps) {
  const current = currentEntry(toc, chapter)
  const render = (entries: TocEntry[], depth: number): ReactNode =>
    entries.map((entry, index) => (
      <li key={index}>
        <Row entry={entry} depth={depth} current={entry === current} onGo={onGo} />
        {entry.children.length > 0 && <ul className="m-0 list-none p-0">{render(entry.children, depth + 1)}</ul>}
      </li>
    ))
  return <ul className="m-0 list-none p-0">{render(toc, 0)}</ul>
}
