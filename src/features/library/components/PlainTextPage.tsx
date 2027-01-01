import { CoverPage, type PageProps } from './CoverPage'
import { TextLines } from './TextLines'

// TXT: only text, without title.
export function PlainTextPage({ className }: PageProps) {
  return (
    <CoverPage className={className}>
      <TextLines y={30} count={22} />
    </CoverPage>
  )
}
