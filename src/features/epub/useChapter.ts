import { useEffect, useState } from 'react'
import { epubChapter } from './api'
import type { Loaded } from './useBookShadow'

// Loads one chapter. The previous one stays on the page until the next
// arrives; a chapter that fails is `data: null` and the others still open.
export function useChapter(id: string, chapter: number, attempt: number) {
  const [loaded, setLoaded] = useState<Loaded | null>(null)
  useEffect(() => {
    let current = true
    const done = (data: Loaded['data']) => current && setLoaded({ chapter, data })
    epubChapter(id, chapter).then(done, (error: unknown) => {
      console.error(error)
      done(null)
    })
    return () => {
      current = false
    }
  }, [id, chapter, attempt])
  return { loaded, loading: loaded?.chapter !== chapter }
}
