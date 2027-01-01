import { useContext, useEffect, useRef, useState } from 'react'
import { coverRequest } from './coverRequest'
import type { Cover } from './coverStore'
import { CoverStoreContext } from './coverStore-context'

// The cover image of a document and the box that says when to ask for it.
// `key` names a version of the document: a new one remounts the caller. While
// `shown` is false, the place of the cover is hidden and it is not asked for.
export function useCover(id: string, key: string, hasImage: boolean, shown: boolean) {
  const store = useContext(CoverStoreContext)
  const box = useRef<HTMLSpanElement>(null)
  const [cover, setCover] = useState<Cover>('pending')
  const request = useRef<ReturnType<typeof coverRequest>>(undefined)
  useEffect(() => {
    if (!hasImage || !box.current) return
    const current = coverRequest(box.current, { store, key, id, show: setCover })
    request.current = current
    return current.release
  }, [store, key, id, hasImage])
  // After the effect above, which makes the request this one tells.
  useEffect(() => request.current?.setShown(shown), [store, key, id, hasImage, shown])
  return { box, cover: hasImage ? cover : ('none' as const) }
}
