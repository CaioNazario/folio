import type { ReactNode } from 'react'
import { useTranslation } from 'react-i18next'
import { DropdownMenu, DropdownMenuContent, DropdownMenuItem, DropdownMenuTrigger } from '@/components/ui/dropdown-menu'
import type { TocEntry } from '@/lib/bindings/TocEntry'
import { cn } from '@/lib/utils'
import { keepPageKeys } from './keepPageKeys'
import { currentEntry } from './toc'
import type { Target } from './target'

type EpubTocProps = { toc: TocEntry[]; chapter: number; onGo: (chapter: number, target: Target) => void; children: ReactNode }

const INDENT_PX = 14

// "Sumário" dropdown (Design/specs/17-epub.md, "Sumário"): the nested
// entries; one that leads nowhere only groups its children.
export function EpubToc({ toc, chapter, onGo, children }: EpubTocProps) {
  const { t } = useTranslation()
  const current = currentEntry(toc, chapter)
  const render = (entries: TocEntry[], depth: number): ReactNode =>
    entries.map((entry, index) => (
      <div key={`${depth}-${index}-${entry.label}`}>
        <TocRow entry={entry} depth={depth} current={entry === current} fallback={t('epub.untitledChapter', { chapter: entry.chapter ?? '' })} onGo={onGo} />
        {render(entry.children, depth + 1)}
      </div>
    ))
  return (
    <DropdownMenu modal={false}>
      <DropdownMenuTrigger asChild>{children}</DropdownMenuTrigger>
      <DropdownMenuContent className={cn('max-h-[60vh] w-80 overflow-y-auto')} aria-label={t('epub.toc')} onKeyDown={keepPageKeys}>
        {render(toc, 0)}
      </DropdownMenuContent>
    </DropdownMenu>
  )
}

type TocRowProps = { entry: TocEntry; depth: number; current: boolean; fallback: string; onGo: EpubTocProps['onGo'] }

function TocRow({ entry, depth, current, fallback, onGo }: TocRowProps) {
  const label = entry.label.trim() || fallback
  const style = { paddingLeft: depth * INDENT_PX + 12 }
  if (entry.chapter === null) return <p style={style} className="m-0 truncate py-1.5 text-ui text-tx-8">{label}</p>
  const chapter = entry.chapter
  const target: Target = entry.anchor ? { kind: 'anchor', id: entry.anchor } : { kind: 'fraction', fraction: 0 }
  return (
    <DropdownMenuItem
      title={label}
      style={style}
      onSelect={() => onGo(chapter, target)}
      className={cn('text-ui text-tx-2', current && 'border-l-2 border-nav-accent')}
    >
      <span className="truncate">{label}</span>
    </DropdownMenuItem>
  )
}
