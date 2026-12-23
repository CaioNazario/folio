import { Info, List, PenLine } from 'lucide-react'
import { Tabs } from 'radix-ui'
import { type ReactNode } from 'react'
import { useTranslation } from 'react-i18next'
import { Button } from '@/components/ui/button'
import { DocumentCover } from '@/features/library/components/DocumentCover'
import type { DocumentProperties } from '@/lib/bindings/DocumentProperties'
import type { TocEntry } from '@/lib/bindings/TocEntry'
import type { Target } from '../target'
import type { Annotations } from '../useAnnotations'
import { BookAnnotations } from './BookAnnotations'
import { BookToc } from './BookToc'

type BookSidebarProps = {
  id: string
  info: DocumentProperties | null
  toc: TocEntry[]
  chapter: number
  onGo: (chapter: number, target: Target) => void
  onInfo: () => void
  annotations: Annotations
}

function BookCard({ id, info, onInfo }: Pick<BookSidebarProps, 'id' | 'info' | 'onInfo'>) {
  const { t } = useTranslation()
  const title = info?.title ?? ''
  return (
    <div className="flex items-center gap-3 px-3.5 py-2.5">
      <DocumentCover id={id} title={title} version={info?.document.modifiedAt} className="h-[81px] w-[54px]" />
      <div className="min-w-0 flex-1">
        <p className="m-0 line-clamp-2 text-ui font-semibold break-words text-tx-1">{title}</p>
        <p className="m-0 truncate text-meta text-tx-8">{info?.metadata?.author}</p>
      </div>
      <Button variant="icon" title={t('epub.sidebar.info')} aria-label={t('epub.sidebar.info')} onClick={onInfo}>
        <Info />
      </Button>
    </div>
  )
}

const PANEL = 'min-h-0 flex-1 overflow-y-auto px-2.5 py-2'

function Tab({ value, icon, label }: { value: string; icon: ReactNode; label: string }) {
  return (
    <Tabs.Trigger
      value={value}
      className="flex flex-1 cursor-pointer flex-col items-center gap-1 rounded-8 py-2 text-micro font-semibold text-tx-8 data-[state=active]:bg-surf-2 data-[state=active]:text-tx-1"
    >
      {icon}
      {label}
    </Tabs.Trigger>
  )
}

// The sidebar of an open book: what it is, then its contents or annotations.
export function BookSidebar({ id, info, toc, chapter, onGo, onInfo, annotations }: BookSidebarProps) {
  const { t } = useTranslation()
  return (
    <Tabs.Root defaultValue="toc" className="flex min-h-0 flex-1 flex-col">
      <BookCard id={id} info={info} onInfo={onInfo} />
      <Tabs.Content value="toc" className={PANEL}>
        <BookToc toc={toc} chapter={chapter} onGo={onGo} />
      </Tabs.Content>
      <Tabs.Content value="annotations" className={PANEL}>
        <BookAnnotations annotations={annotations} toc={toc} onOpen={(item) => onGo(item.chapter, { kind: 'offset', offset: item.start })} />
      </Tabs.Content>
      <Tabs.List aria-label={t('epub.sidebar.tabs')} className="flex gap-1.5 border-t border-surf-4 p-2">
        <Tab value="toc" icon={<List size={16} aria-hidden="true" />} label={t('epub.toc')} />
        <Tab value="annotations" icon={<PenLine size={16} aria-hidden="true" />} label={t('epub.sidebar.annotations')} />
      </Tabs.List>
    </Tabs.Root>
  )
}
