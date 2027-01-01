import { type RefObject, useCallback, useRef, useState } from 'react'
import type { RelativePath } from '@/lib/bindings/RelativePath'
import { useReportError } from '@/lib/useReportError'
import { listDir } from './api'
import { parentPaths, pathKey, samePath, toTreeLevel, toShownFolder } from './sidebarData'
import type { FolderRef, TreeLevel } from './types'

const EMPTY: TreeLevel = { folders: [], documents: [] }

// Contents of the opened folders, keyed by path. `levelsRef` has each one as soon
// as it arrives, before the render that shows it.
function useFolderContents() {
  const levelsRef = useRef(new Map<string, TreeLevel>())
  const report = useReportError()
  const [children, setChildren] = useState<ReadonlyMap<string, TreeLevel>>(new Map())
  const load = useCallback(
    (path: RelativePath, onError: (error: unknown) => void = report) =>
      listDir(path)
        .then((contents) => {
          levelsRef.current.set(pathKey(path), toTreeLevel(contents))
          setChildren(new Map(levelsRef.current))
        })
        .catch(onError),
    [report],
  )
  return { children, levelsRef, load }
}

type Load = ReturnType<typeof useFolderContents>['load']

// The folders open now, and their reload.
function useExpandedFolders(opened: RefObject<Map<string, RelativePath>>, load: Load) {
  const expanded = useCallback(() => [...opened.current.values()], [opened])
  const reloadOpen = useCallback((onError?: (error: unknown) => void) => Promise.all(expanded().map((path) => load(path, onError))), [expanded, load])
  return { expanded, reloadOpen }
}

// Which folders are open, keeping each one's path to reload it.
function useOpenFolders(load: Load, onExpand: (paths: RelativePath[]) => void) {
  const opened = useRef(new Map<string, RelativePath>())
  const [openKeys, setOpenKeys] = useState<ReadonlySet<string>>(new Set())
  const open = useCallback(
    (paths: RelativePath[]) => {
      paths.forEach((path) => opened.current.set(pathKey(path), path))
      setOpenKeys(new Set(opened.current.keys()))
      if (paths.length > 0) onExpand(paths)
      return Promise.all(paths.map((path) => load(path)))
    },
    [load, onExpand],
  )
  const toggle = useCallback(
    ({ path }: FolderRef) => (opened.current.delete(pathKey(path)) ? setOpenKeys(new Set(opened.current.keys())) : void open([path])),
    [open],
  )
  const openAll = useCallback((paths: RelativePath[]) => open(paths.filter((path) => !opened.current.has(pathKey(path)))), [open])
  const { expanded, reloadOpen } = useExpandedFolders(opened, load)
  return { openKeys, toggle, expanded, reloadOpen, openAll }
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

// A folder that left while it was open fails to list: the reload that follows
// a change on disk says nothing about it.
const ignore = () => {}

type ReloadOpen = ReturnType<typeof useExpandedFolders>['reloadOpen']

// The root's contents, and the reload of everything on screen, which resolves
// once it has all arrived.
function useRootLevel(reloadOpen: ReloadOpen) {
  const report = useReportError()
  const [root, setRoot] = useState<TreeLevel | null>(null)
  const latestRef = useRef<TreeLevel | null>(null)
  const reloadWith = useCallback(
    (onError: (error: unknown) => void, onFolderError?: (error: unknown) => void) => {
      const listed = listDir(null).then((contents) => {
        latestRef.current = toTreeLevel(contents)
        setRoot(latestRef.current)
      })
      return Promise.all([listed.catch(onError), reloadOpen(onFolderError)])
    },
    [reloadOpen],
  )
  const reload = useCallback(() => void reloadWith(report), [reloadWith, report])
  const catchUp = useCallback(() => reloadWith(report, ignore), [reloadWith, report])
  return { root, latestRef, reload, catchUp }
}

// The root and the expanded folders, as the last listing of each has them.
function useShownFolders(rootRef: RefObject<TreeLevel | null>, levelsRef: RefObject<Map<string, TreeLevel>>, expanded: () => RelativePath[]) {
  return useCallback(() => [toShownFolder(null, rootRef.current), ...expanded().map((path) => toShownFolder(path, levelsRef.current.get(pathKey(path))))], [rootRef, levelsRef, expanded])
}

// Project tree, loaded lazily: the root at once, each folder when opened.
// `onExpand` hears of each folder that opens.
export function useTree(onExpand: (paths: RelativePath[]) => void) {
  const { children, levelsRef, load } = useFolderContents()
  const { openKeys, toggle, expanded, reloadOpen, openAll } = useOpenFolders(load, onExpand)
  const { root, latestRef, reload, catchUp } = useRootLevel(reloadOpen)
  const reveal = useReveal(openAll)
  const shown = useShownFolders(latestRef, levelsRef, expanded)
  const openFolder = useCallback((path: RelativePath) => void openAll([path]), [openAll])
  return { root: root ?? EMPTY, loaded: root !== null, children, openKeys, toggle, openFolder, reload, catchUp, shown, reveal }
}
