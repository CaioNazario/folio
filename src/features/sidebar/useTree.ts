import { useCallback, useRef, useState } from 'react'
import type { RelativePath } from '@/lib/bindings/RelativePath'
import { useReportError } from '@/lib/useReportError'
import { listDir } from './api'
import { parentPaths, pathKey, samePath, toTreeLevel } from './sidebarData'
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
  const open = useCallback(
    (paths: RelativePath[]) => {
      paths.forEach((path) => opened.current.set(pathKey(path), path))
      setOpenKeys(new Set(opened.current.keys()))
      return Promise.all(paths.map(load))
    },
    [load],
  )
  const toggle = useCallback(
    ({ path }: FolderRef) => (opened.current.delete(pathKey(path)) ? setOpenKeys(new Set(opened.current.keys())) : void open([path])),
    [open],
  )
  const openAll = useCallback((paths: RelativePath[]) => open(paths.filter((path) => !opened.current.has(pathKey(path)))), [open])
  const reloadOpen = useCallback(() => opened.current.forEach((path) => void load(path)), [load])
  return { openKeys, toggle, reloadOpen, openAll }
}

// Opens the folders above the document at `path`, so that its row shows,
// and gives its id: null when it is no longer there.
function useReveal(openAll: (paths: RelativePath[]) => Promise<unknown>) {
  const report = useReportError()
  return useCallback(
    async (path: RelativePath) => {
      const parents = parentPaths(path)
      await openAll(parents)
      const contents = await listDir(parents.at(-1) ?? null).catch(report)
      return contents?.documents.find((document) => samePath(document.path, path))?.id ?? null
    },
    [openAll, report],
  )
}

// Project tree, loaded lazily: the root at once, each folder when opened.
export function useTree() {
  const report = useReportError()
  const [root, setRoot] = useState<TreeLevel | null>(null)
  const { children, load } = useFolderContents()
  const { openKeys, toggle, reloadOpen, openAll } = useOpenFolders(load)
  const reveal = useReveal(openAll)
  const reload = useCallback(() => {
    listDir(null).then((contents) => setRoot(toTreeLevel(contents))).catch(report)
    reloadOpen()
  }, [reloadOpen, report])
  const openFolder = useCallback((path: RelativePath) => void openAll([path]), [openAll])
  return { root: root ?? EMPTY, loaded: root !== null, children, openKeys, toggle, openFolder, reload, reveal }
}
