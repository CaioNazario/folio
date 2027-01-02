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

// Paper sheet (Design/specs/05-document-view.md, 5.5), for MD, TXT and RTF.
// The article is what scrolls; the sheet in it has the height of its text, and
// at least the reference's, unless the stage is shorter. Every size of the sheet
// is times the zoom; its side margins stop growing once the sheet does.
const SHEET = [
  'mx-auto w-[calc(100%-52px)] max-w-[calc(780px*var(--zoom))] min-h-[min(calc(940px*var(--zoom)),calc(100%-22px))] shrink-0',
  'rounded-10 bg-paper px-[min(calc(74px*var(--zoom)),9.5cqw)] py-[calc(66px*var(--zoom))] text-[calc(17px*var(--zoom))] leading-[1.65] break-words',
  // A narrow stage.
  '@max-[681px]:w-[calc(100%-24px)] @max-[681px]:px-[min(calc(26px*var(--zoom)),9.5cqw)] @max-[681px]:py-[calc(34px*var(--zoom))]',
  // Android's drawer layout: the sheet is the whole stage (12-android.md).
  'drawer:w-full drawer:max-w-none drawer:min-h-full drawer:rounded-none drawer:px-[min(calc(26px*var(--zoom)),9.5cqw)] drawer:py-[calc(34px*var(--zoom))]',
].join(' ')

// All the room under the sheet, there only when the sheet passes the stage, so
// it is not part of the text: the reference's 122px, or what keeps the last line
// above the buttons. Without buttons (fullscreen), the reference's 22px.
const SHEET_END = [
  'h-[max(22px,min(var(--stage-end,0px),122px),calc(var(--stage-end,0px)-66px*var(--zoom)))]',
  '@max-[681px]:h-[max(22px,min(var(--stage-end,0px),122px),calc(var(--stage-end,0px)-34px*var(--zoom)))]',
  'drawer:h-[max(0px,calc(var(--stage-end,0px)-34px*var(--zoom)))]',
].join(' ')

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
      className="@container flex size-full flex-col overflow-x-auto overflow-y-auto pt-[26px] font-serif text-paper-tx drawer:bg-paper drawer:pt-0"
    >
      <div className={SHEET}>{children}</div>
      <StageEnd className={SHEET_END} />
    </article>
  )
}
