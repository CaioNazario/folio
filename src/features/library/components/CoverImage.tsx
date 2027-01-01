import { useState } from 'react'

type Props = { url: string; book: boolean; className: string }

// Whether the image at the full width of the box would pass its height.
function isTallerThanBox(image: HTMLImageElement): boolean {
  const box = image.parentElement
  if (!box?.clientHeight) return false
  return image.naturalHeight * box.clientWidth > (box.clientHeight + 1) * image.naturalWidth
}

// A book cover is cut to 2:3; a page or picture shows whole, shrunk to the
// height of the box when it would pass it (Design/specs/04-home.md, "Capa").
export function CoverImage({ url, book, className }: Props) {
  // Hidden until measured: a tall image never paints over what is above.
  const [tall, setTall] = useState<boolean>()
  const hidden = tall === undefined ? 'invisible' : ''
  const page = tall ? 'h-full self-center' : `w-full ${hidden}`
  return (
    <img
      alt=""
      src={url}
      onLoad={(event) => setTall(isTallerThanBox(event.currentTarget))}
      className={`shrink-0 ${book ? 'aspect-2/3 w-full object-cover' : page} ${className}`}
    />
  )
}
