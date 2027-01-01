import { useTranslation } from 'react-i18next'
import { SectionLabel } from '@/components/ui/section-label'
import type { DocumentRef } from '@/features/sidebar/types'
import type { LibraryDocument } from '@/lib/bindings/LibraryDocument'
import { recentDocuments } from '../recentDocuments'
import { useToday } from '../useToday'
import { ContinueCard } from './ContinueCard'

type Props = { documents: LibraryDocument[]; onOpen: (document: DocumentRef) => void }

// The columns are the ones of the reference (`.cont`): those with a card share
// the width. The drawer has one (Design/specs/12-android.md).
const CARDS = 'm-0 grid list-none grid-cols-[repeat(auto-fit,minmax(280px,1fr))] gap-3.5 p-0 drawer:grid-cols-1'

// "Continuar lendo" (Design/specs/04-home.md): absent until something was opened.
export function ContinueReading({ documents, onOpen }: Props) {
  const { t } = useTranslation()
  const recents = recentDocuments(documents)
  const now = new Date(useToday())
  if (recents.length === 0) return null
  return (
    <>
      <div className="mt-7 mb-[13px] flex">
        <SectionLabel tone="home" id="library-continue">
          {t('library.continueReading')}
        </SectionLabel>
      </div>
      <ul aria-labelledby="library-continue" className={CARDS}>
        {recents.map((document) => (
          <li key={document.id} className="min-w-0">
            <ContinueCard document={document} now={now} onOpen={onOpen} />
          </li>
        ))}
      </ul>
    </>
  )
}
