import { useMemo, useRef } from 'react'
import { useTranslation } from 'react-i18next'
import type { SidebarActions, SidebarData, SidebarInbox, SidebarTrash, TreeView } from '../types'
import { useDocumentDrag } from '../useDocumentDrag'
import { useSearch } from '../useSearch'
import { BrowseSections } from './BrowseSections'
import { DragGhost } from './DragGhost'
import { RowContexts } from './RowContexts'
import { SearchResults } from './SearchResults'
import { SidebarActions as Actions } from './SidebarActions'
import { SidebarFooter } from './SidebarFooter'
import { SidebarHeader } from './SidebarHeader'

type SidebarProps = {
  data: SidebarData
  tree: TreeView
  /** Null while the inbox folder is inside the workspace. */
  inbox: SidebarInbox | null
  /** Absent in the shells that have no trash. */
  trash?: SidebarTrash
  actions: SidebarActions
  selectedId: string | null
  now: Date
  /** Collapsed, it stays mounted but hidden, so it comes back as it was. */
  collapsed: boolean
  onCollapse: () => void
}

// Sidebar column (Design/specs/02-layout.md and 03-sidebar.md).
export function Sidebar({ data, tree, inbox, trash, actions, selectedId, now, collapsed, onCollapse }: SidebarProps) {
  const { t } = useTranslation()
  const pinnedKeys = useMemo(() => new Set(data.favorites.map((item) => item.key)), [data.favorites])
  const scrollArea = useRef<HTMLDivElement>(null)
  const drag = useDocumentDrag({ ...actions.documentDrag, onHoverOpen: (folder) => tree.openFolder(folder.path) }, scrollArea)
  const search = useSearch()
  const openFirst = () => search.results?.[0] && actions.onOpenDocument(search.results[0])
  return (
    <aside
      aria-label={t('shell.sidebar')}
      hidden={collapsed}
      className="flex w-[max(196px,min(272px,24vw))] shrink-0 flex-col border-r border-line-3 bg-bg-rail drawer:min-h-0 drawer:w-auto drawer:min-w-0 drawer:flex-1 drawer:border-r-0 drawer:select-none [&[hidden]]:hidden"
    >
      <SidebarHeader onHome={actions.onHome} onCollapse={onCollapse} />
      <Actions onImport={actions.onImport} search={search} onOpenFirst={openFirst} />
      <RowContexts documentMenu={actions.documentMenu} folderMenu={actions.folderMenu} drag={drag}>
        <div ref={scrollArea} className="min-h-0 flex-1 overflow-y-auto px-2 pt-1.5 pb-3">
          {search.active ? (
            <SearchResults search={search} selectedId={selectedId} onOpenDocument={actions.onOpenDocument} />
          ) : (
            <BrowseSections data={data} tree={tree} inbox={inbox} trash={trash} actions={actions} pinnedKeys={pinnedKeys} selectedId={selectedId} now={now} />
          )}
        </div>
      </RowContexts>
      {drag.view && <DragGhost view={drag.view} ghost={drag.ghost} />}
      <SidebarFooter workspace={data.workspace} />
    </aside>
  )
}
