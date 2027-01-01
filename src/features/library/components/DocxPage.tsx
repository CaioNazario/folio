import { useTitleLines } from '../useTitleLines'
import { CoverPage, type PageProps } from './CoverPage'
import { PageTitle } from './PageTitle'
import { TextLines } from './TextLines'

// DOCX, and an EPUB, PDF or image without cover: title, text and a section bar.
export function DocxPage({ title, className }: PageProps) {
  const lines = useTitleLines(title, 12.5, 3)
  return (
    <CoverPage className={className}>
      <PageTitle lines={lines} />
      {/* The reference has a title of two lines: one line less, 10 less. */}
      <TextLines y={66 + (lines.length - 2) * 10} count={9} />
      <rect x="24" y="166" width="80" height="6" rx="3" className="fill-cover-section" />
      <TextLines y={184} count={8} />
    </CoverPage>
  )
}
