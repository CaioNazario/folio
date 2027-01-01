import { useCallback, useEffect, useRef, useState } from 'react'
import { onScanFinished } from '@/features/workspace/api'
import { useReportError } from '@/lib/useReportError'
import { getFavorites, getRecentDocuments, getWorkspaceSummary, toggleFavoriteDir, toggleFavoriteDocument } from './api'
import { toFavoriteItem, toRecentItem, toWorkspaceSummary } from './sidebarData'
import type { FavoriteItem, PinTarget, RecentItem, WorkspaceSummary } from './types'
import { type RefreshTarget, useFolderRefresh } from './useFolderRefresh'
import { useTree } from './useTree'

// Favorites, recents and the footer summary, each with its own reload.
function useSidebarLists() {
  const report = useReportError()
  const [favorites, setFavorites] = useState<FavoriteItem[]>([])
  const [recents, setRecents] = useState<RecentItem[] | null>(null)
  const [workspace, setWorkspace] = useState<WorkspaceSummary | null>(null)
  const reloadFavorites = useCallback(() => getFavorites().then((list) => setFavorites(list.map(toFavoriteItem))).catch(report), [report])
  const reloadRecents = useCallback(() => getRecentDocuments().then((list) => setRecents(list.map(toRecentItem))).catch(report), [report])
  const reloadSummary = useCallback(() => getWorkspaceSummary().then((summary) => setWorkspace(toWorkspaceSummary(summary))).catch(report), [report])
  const data = { favorites, recents: recents ?? [], recentsLoaded: recents !== null, workspace }
  return { data, reloadFavorites, reloadRecents, reloadSummary }
}

// Loads now and again after every scan.
function useScanFinished(reload: () => void) {
  useEffect(() => {
    reload()
    const unlisten = onScanFinished(reload)
    return () => void unlisten.then((stop) => stop())
  }, [reload])
}

// The tree and what keeps it, and `lists`, in step with the disk.
function useRefreshedTree(lists: () => void) {
  const report = useReportError()
  const target = useRef<RefreshTarget | null>(null)
  const latestReport = useRef(report)
  const tree = useTree(useFolderRefresh(target, latestReport))
  const { shown, catchUp } = tree
  useEffect(() => {
    latestReport.current = report
    target.current = { shown, catchUp: () => (lists(), catchUp()) }
  }, [report, shown, catchUp, lists])
  return tree
}

// Sidebar data from the workspace commands. Everything reloads when a scan
// finishes, an opened document turns out gone or the disk changed outside
// Folio; favorites after a pin, recents after a document opens. `onReload`
// hears of each of the first three, for what else lists the workspace.
export function useSidebar(onReload: () => void) {
  const report = useReportError()
  const { data, reloadFavorites, reloadRecents, reloadSummary } = useSidebarLists()
  const reloadAll = useCallback(() => {
    onReload()
    void Promise.all([reloadFavorites(), reloadRecents(), reloadSummary()])
  }, [onReload, reloadFavorites, reloadRecents, reloadSummary])
  const tree = useRefreshedTree(reloadAll)
  const { reload: reloadTree } = tree
  const reload = useCallback(() => {
    reloadTree()
    reloadAll()
  }, [reloadTree, reloadAll])
  useScanFinished(reload)
  const togglePin = (target: PinTarget) =>
    (target.kind === 'document' ? toggleFavoriteDocument(target.id) : toggleFavoriteDir(target.path)).then(reloadFavorites).catch(report)
  return { data, tree, togglePin, reload, reloadRecents }
}
