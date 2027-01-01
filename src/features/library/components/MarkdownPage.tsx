import { useTitleLines } from '../useTitleLines'
import { CoverPage, type PageProps } from './CoverPage'
import { MarkdownSection } from './MarkdownSection'
import { PageTitle } from './PageTitle'
import { TextLines } from './TextLines'

// Markdown: "# title" and the first "## section"; without one, only text.
export function MarkdownPage({ title, section, className }: PageProps) {
  const lines = useTitleLines(`# ${title}`, 12.5, 3)
  return (
    <CoverPage className={className}>
      <PageTitle lines={lines} />
      {/* Each extra line of the title pushes the rest down; the page cuts the end. */}
      <g transform={`translate(0 ${(lines.length - 1) * 15})`}>
        {section ? <MarkdownSection section={section} /> : <TextLines y={52} count={21} />}
      </g>
    </CoverPage>
  )
}
