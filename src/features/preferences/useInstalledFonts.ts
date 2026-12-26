import { useEffect, useState } from 'react'
import { listFonts } from './api'

/**
 * The families of the system, asked for when the caller mounts. Empty while
 * loading, where the system has no list (Android) and when listing fails.
 */
export function useInstalledFonts() {
  const [families, setFamilies] = useState<string[]>([])
  useEffect(() => {
    listFonts().then(setFamilies, () => setFamilies([]))
  }, [])
  return families
}
