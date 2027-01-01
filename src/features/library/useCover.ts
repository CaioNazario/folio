import { useEffect, useRef, useState } from 'react'
import { type Cover, requestCoverWhenNear } from './coverRequest'

// The cover image of a document and the box that says when to ask for it. A
// new version of the document remounts the caller, which asks again.
export function useCover(id: string, hasImage: boolean) {
  const box = useRef<HTMLSpanElement>(null)
  const [cover, setCover] = useState<Cover>('pending')
  useEffect(() => {
    if (!hasImage || !box.current) return
    return requestCoverWhenNear(box.current, id, setCover)
  }, [id, hasImage])
  return { box, cover: hasImage ? cover : ('none' as const) }
}
