import { type RefObject, useEffect, useRef } from 'react'

// A ref for an `<img>` that shows `bytes` through a blob URL, revoked when
// the bytes change or the display unmounts. The URL is set on the element,
// not through state, so it lives exactly as long as the effect.
export function useBlobImage(bytes: ArrayBuffer, type: string): RefObject<HTMLImageElement | null> {
  const image = useRef<HTMLImageElement>(null)
  useEffect(() => {
    const node = image.current
    if (!node) return
    const url = URL.createObjectURL(new Blob([bytes], { type }))
    node.src = url
    return () => URL.revokeObjectURL(url)
  }, [bytes, type])
  return image
}
