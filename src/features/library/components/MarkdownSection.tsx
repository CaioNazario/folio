import { useTitleLines } from '../useTitleLines'
import { PageTitle } from './PageTitle'
import { TextLines } from './TextLines'

const BULLETS = [120, 108, 96, 84]

// The body of a Markdown page with a section: text, heading, list and text.
export function MarkdownSection({ section }: { section: string }) {
  const heading = useTitleLines(`## ${section}`, 12.5, 1)
  return (
    <>
      <TextLines y={52} count={4} />
      <PageTitle lines={heading} y={112} />
      {BULLETS.map((width, index) => (
        <g key={width}>
          <circle cx="28" cy={130 + index * 15} r="2.4" className="fill-cover-bullet" />
          <rect x="38" y={128 + index * 15} width={width} height="4" rx="2" className="fill-cover-line" />
        </g>
      ))}
      <TextLines y={204} count={6} />
    </>
  )
}
