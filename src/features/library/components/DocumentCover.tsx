import { useRef } from 'react'
import { FORMAT_TEXT } from '@/components/ui/format-colors'
import type { Format } from '@/lib/bindings/Format'
import { cn } from '@/lib/utils'
import { useCover } from '../useCover'

type DocumentCoverProps = {
  id: string
  /** Title and format of the generated cover; a thumbnail has neither. */
  title?: string
  format?: Format
  /** Changes when the file does, so the image is asked again. */
  version?: number
  /** The box: width and height or aspect ratio. */
  className?: string
}

// Paper with the title and the format, or with ruled lines when tiny.
function GeneratedCover({ title, format }: Pick<DocumentCoverProps, 'title' | 'format'>) {
  if (!title)
    return (
      <span className="flex h-full w-full flex-col gap-[3px] rounded-[inherit] bg-paper p-1">
        <span className="h-[3px] w-3/4 bg-paper-mut" />
        <span className="h-px w-full bg-paper-rule" />
        <span className="h-px w-full bg-paper-rule" />
        <span className="h-px w-2/3 bg-paper-rule" />
      </span>
    )
  return (
    <span className="flex h-full w-full flex-col justify-between gap-1 overflow-hidden rounded-[inherit] border border-paper-edge bg-paper p-[10%]">
      <span className="line-clamp-4 text-micro font-semibold break-words text-paper-tx">{title}</span>
      {format && <span className={`text-micro font-semibold uppercase ${FORMAT_TEXT[format]}`}>{format}</span>}
    </span>
  )
}

// The image when the document has a cover, bottom aligned in its box.
export function DocumentCover({ id, title, format, version, className }: DocumentCoverProps) {
  const ref = useRef<HTMLSpanElement>(null)
  const url = useCover(ref, id, version)
  return (
    <span ref={ref} aria-hidden="true" className={cn('flex shrink-0 items-end overflow-hidden rounded-8', className)}>
      {url ? (
        <img src={url} alt="" draggable={false} className="max-h-full w-full rounded-[inherit] object-cover shadow-card" />
      ) : (
        <GeneratedCover title={title} format={format} />
      )}
    </span>
  )
}
