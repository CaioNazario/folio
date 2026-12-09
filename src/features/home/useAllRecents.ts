import { useEffect, useState } from 'react'
import { ALL_RECENTS, getRecentDocuments } from '@/features/sidebar/api'
import { toRecentItem } from '@/features/sidebar/sidebarData'
import type { RecentItem } from '@/features/sidebar/types'
import { useReportError } from '@/lib/useReportError'

// Every recent document the core keeps, loaded when the list opens; null
// until it answers.
export function useAllRecents(): RecentItem[] | null {
  const report = useReportError()
  const [recents, setRecents] = useState<RecentItem[] | null>(null)
  useEffect(() => {
    getRecentDocuments(ALL_RECENTS)
      .then((list) => setRecents(list.map(toRecentItem)))
      .catch(report)
  }, [report])
  return recents
}
