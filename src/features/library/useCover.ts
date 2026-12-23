import { type RefObject, useEffect, useState } from 'react'
import { loadCover } from './coverLoader'

// True from the first time the element is on screen.
function useSeen(ref: RefObject<HTMLElement | null>): boolean {
  const [seen, setSeen] = useState(() => typeof IntersectionObserver === 'undefined')
  useEffect(() => {
    if (seen || !ref.current) return
    const observer = new IntersectionObserver((entries) => entries.some((entry) => entry.isIntersecting) && setSeen(true))
    observer.observe(ref.current)
    return () => observer.disconnect()
  }, [ref, seen])
  return seen
}

/** The blob URL of the cover, or null while there is none to show. */
export function useCover(ref: RefObject<HTMLElement | null>, id: string, version?: number): string | null {
  const seen = useSeen(ref)
  const [url, setUrl] = useState<string | null>(null)
  useEffect(() => {
    if (!seen) return
    const abort = new AbortController()
    let made: string | null = null
    void loadCover(id, abort.signal).then((bytes) => {
      if (abort.signal.aborted) return
      made = bytes && URL.createObjectURL(new Blob([bytes], { type: 'image/jpeg' }))
      setUrl(made)
    })
    return () => {
      abort.abort()
      if (made) URL.revokeObjectURL(made)
      setUrl(null)
    }
  }, [seen, id, version])
  return url
}
