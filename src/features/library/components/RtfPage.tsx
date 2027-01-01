import { useTitleLines } from '../useTitleLines'
import { CoverPage, type PageProps } from './CoverPage'
import { PageTitle } from './PageTitle'
import { TextLines } from './TextLines'

// RTF: title and continuous text.
export function RtfPage({ title, className }: PageProps) {
  const lines = useTitleLines(title, 12.5, 3)
  return (
    <CoverPage className={className}>
      <PageTitle lines={lines} />
      <TextLines y={56 + (lines.length - 1) * 10} count={18} />
    </CoverPage>
  )
}
