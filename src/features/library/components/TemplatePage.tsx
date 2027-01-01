import type { Format } from '@/lib/bindings/Format'
import type { PageProps } from './CoverPage'
import { DocxPage } from './DocxPage'
import { MarkdownPage } from './MarkdownPage'
import { OdtPage } from './OdtPage'
import { PlainTextPage } from './PlainTextPage'
import { RtfPage } from './RtfPage'
import { SpreadsheetPage } from './SpreadsheetPage'

// The drawing of each format; EPUB, PDF and images fall to the one of DOCX.
const PAGES: Record<Format, (props: PageProps) => React.ReactNode> = {
  docx: DocxPage,
  epub: DocxPage,
  pdf: DocxPage,
  png: DocxPage,
  jpeg: DocxPage,
  rtf: RtfPage,
  odt: OdtPage,
  md: MarkdownPage,
  txt: PlainTextPage,
  xlsx: (props) => <SpreadsheetPage {...props} band="fill-cover-xlsx" />,
  csv: (props) => <SpreadsheetPage {...props} band="fill-cover-csv" />,
  ods: (props) => <SpreadsheetPage {...props} band="fill-cover-ods" />,
}

export function TemplatePage({ format, ...props }: PageProps & { format: Format }) {
  const Page = PAGES[format]
  return <Page {...props} />
}
