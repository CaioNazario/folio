import { useTitleLines } from '../useTitleLines'
import { CoverPage, type PageProps } from './CoverPage'
import { PageTitle } from './PageTitle'
import { TextLines } from './TextLines'

// ODT: the title inside a blue band. A third line moves the title up.
export function OdtPage({ title, className }: PageProps) {
  const lines = useTitleLines(title, 18, 3)
  return (
    <CoverPage className={className}>
      <rect width="200" height="98" className="fill-cover-odt" />
      <PageTitle lines={lines} y={lines.length > 2 ? 38 : 58} step={20} size={18} color="fill-cover-odt-title" />
      <TextLines y={122} count={13} />
    </CoverPage>
  )
}
