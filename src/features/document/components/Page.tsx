import { type CSSProperties, type ReactNode, type RefObject, type UIEvent, useRef } from 'react'
import { scrollFraction } from '../stageRoom'
import { useKeptScroll } from '../useKeptScroll'
import { StageEnd } from './StageEnd'

type PageProps = {
  zoom: number
  children: ReactNode
  /** Scroll fraction to restore when the page appears. */
  initialScroll?: number | null
  onScrollFraction?: (fraction: number) => void
  /** The scrolling element, for the page keys. */
  pageRef?: RefObject<HTMLElement | null>
}

// Paper page (Design/specs/05-document-view.md, 5.5). Typography scales with
// the page width (container queries) times the zoom (--zoom). MD and TXT
// scroll inside the page.
export function Page({ zoom, children, initialScroll, onScrollFraction, pageRef }: PageProps) {
  const own = useRef<HTMLElement>(null)
  const element = pageRef ?? own
  const keepFraction = useKeptScroll(element, initialScroll ?? 0)
  const style = { '--zoom': zoom / 100 } as CSSProperties
  const onScroll = (event: UIEvent<HTMLElement>) => {
    const fraction = scrollFraction(event.currentTarget)
    keepFraction(fraction)
    onScrollFraction?.(fraction)
  }
  return (
    <article
      ref={element}
      style={style}
      onScroll={onScroll}
      className="@container flex h-[97%] w-[97%] flex-col overflow-y-auto rounded-7 border border-paper-edge drawer:size-full drawer:rounded-none drawer:border-0 bg-paper px-[4.6cqw] py-[3.6cqw] font-serif text-paper-tx shadow-page"
    >
      {children}
      {/* The padding under the text already is part of the room. */}
      <StageEnd className="h-[max(0px,calc(var(--stage-end,0px)-3.6cqw))]" />
    </article>
  )
}
