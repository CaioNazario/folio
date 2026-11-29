import { useCallback, useRef, useState } from 'react'
import type { RelativePath } from '@/lib/bindings/RelativePath'
import { useReportError } from '@/lib/useReportError'
import { listDir } from './api'
import { pathKey, toTreeLevel } from './sidebarData'
import type { FolderRef, TreeLevel } from './types'

const EMPTY: TreeLevel = { folders: [], documents: [] }

// Contents of the opened folders, keyed by path.
function useFolderContents() {
  const report = useReportError()
  const [children, setChildren] = useState<ReadonlyMap<string, TreeLevel>>(new Map())
  const load = useCallback(
    (path: RelativePath) =>
      listDir(path)
        .then((contents) => setChildren((map) => new Map(map).set(pathKey(path), toTreeLevel(contents))))
        .catch(report),
    [report],
  )
  return { children, load }
}

// Which folders are open, keeping each one's path to reload it.
function useOpenFolders(load: (path: RelativePath) => Promise<unknown>) {
  const opened = useRef(new Map<string, RelativePath>())
  const [openKeys, setOpenKeys] = useState<ReadonlySet<string>>(new Set())
  const toggle = useCallback(
    ({ path }: FolderRef) => {
      const key = pathKey(path)
      const wasOpen = opened.current.delete(key)
      if (!wasOpen) opened.current.set(key, path)
      setOpenKeys(new Set(opened.current.keys()))
      if (!wasOpen) void load(path)
    },
    [load],
  )
  const reloadOpen = useCallback(() => opened.current.forEach((path) => void load(path)), [load])
  return { openKeys, toggle, reloadOpen }
}

// Project tree, loaded lazily: the root at once, each folder when opened.
export function useTree() {
  const report = useReportError()
  const [root, setRoot] = useState<TreeLevel | null>(null)
  const { children, load } = useFolderContents()
  const { openKeys, toggle, reloadOpen } = useOpenFolders(load)
  const reload = useCallback(() => {
    listDir(null).then((contents) => setRoot(toTreeLevel(contents))).catch(report)
    reloadOpen()
  }, [reloadOpen, report])
  return { root: root ?? EMPTY, loaded: root !== null, children, openKeys, toggle, reload }
}
