import { useEffect, useState } from 'react'
import { getProperties } from '@/features/document/api'
import type { DocumentProperties } from '@/lib/bindings/DocumentProperties'

/** Title, author and language of the open book; null until read, or when they cannot be. */
export function useBookInfo(id: string): DocumentProperties | null {
  const [info, setInfo] = useState<DocumentProperties | null>(null)
  useEffect(() => {
    let stale = false
    getProperties(id).then((read) => !stale && setInfo(read), console.error)
    return () => {
      stale = true
    }
  }, [id])
  return info
}
