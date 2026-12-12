import { useTranslation } from 'react-i18next'
import { Button } from '@/components/ui/button'
import type { TocEntry } from '@/lib/bindings/TocEntry'
import { labelOf } from './toc'

type ChapterButtonProps = {
  direction: 'previous' | 'next'
  chapter: number
  total: number
  toc: TocEntry[]
  onClick: () => void
}

// "Capítulo anterior" and "Próximo capítulo" (Design/specs/17-epub.md,
// "Rolagem"): there is no continuous scroll between chapters. The label under
// the button is the title of the chapter it opens.
export function ChapterButton({ direction, chapter, total, toc, onClick }: ChapterButtonProps) {
  const { t } = useTranslation()
  const target = direction === 'next' ? chapter + 1 : chapter - 1
  if (target < 1 || target > total) return null
  const title = labelOf(toc, target)
  return (
    <div className="flex flex-col items-center gap-1 px-4 py-6">
      <Button onClick={onClick}>{t(direction === 'next' ? 'epub.nextChapter' : 'epub.previousChapter')}</Button>
      {title && <span className="max-w-full truncate text-[12px] text-tx-8">{title}</span>}
    </div>
  )
}
