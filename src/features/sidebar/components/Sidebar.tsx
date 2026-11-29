import { PanelLeftClose } from 'lucide-react'
import { useMemo, useRef } from 'react'
import { useTranslation } from 'react-i18next'
import { Button } from '@/components/ui/button'
import { Logo } from '@/components/ui/logo'
import { useDocumentDrag } from '../useDocumentDrag'
import { DragGhost } from './DragGhost'
import { RowContexts } from './RowContexts'
import type { SidebarActions, SidebarData, SidebarInbox, TreeView } from '../types'
import { FavoritesSection } from './FavoritesSection'
import { InboxRow } from './InboxRow'
import { ProjectsSection } from './ProjectsSection'
import { RecentsSection } from './RecentsSection'
import { SidebarActions as Actions } from './SidebarActions'
import { SidebarFooter } from './SidebarFooter'

type SidebarProps = {
  data: SidebarData
  tree: TreeView
  /** Null while the inbox folder is inside the workspace. */
  inbox: SidebarInbox | null
  actions: SidebarActions
  selectedId: string | null
  now: Date
  /** Collapsed, it stays mounted but hidden, so it comes back as it was. */
  collapsed: boolean
  onCollapse: () => void
}

// Sidebar column (Design/specs/02-layout.md and 03-sidebar.md).
export function Sidebar({ data, tree, inbox, actions, selectedId, now, collapsed, onCollapse }: SidebarProps) {
  const { t } = useTranslation()
  const pinnedKeys = useMemo(() => new Set(data.favorites.map((item) => item.key)), [data.favorites])
  const shared = { pinnedKeys, onOpenDocument: actions.onOpenDocument, onTogglePin: actions.onTogglePin }
  const openFavorite = (id: string, name: string) => actions.onOpenDocument({ id, name })
  const scrollArea = useRef<HTMLDivElement>(null)
  const drag = useDocumentDrag({ ...actions.documentDrag, onHoverOpen: (folder) => tree.openFolder(folder.path) }, scrollArea)
  return (
    <aside
      aria-label={t('shell.sidebar')}
      hidden={collapsed}
      className="flex min-w-[196px] flex-[0_0_min(272px,24vw)] flex-col border-r border-surf-4 bg-bg [&[hidden]]:hidden"
    >
      <header className="flex h-[46px] shrink-0 items-center gap-[9px] border-b border-line-1 px-[14px] text-tx-1">
        <button
          type="button"
          onClick={actions.onHome}
          aria-label={t('sidebar.home')}
          title={t('sidebar.home')}
          className="flex cursor-pointer rounded-8 text-tx-1"
        >
          <Logo />
        </button>
        <Button variant="iconSmall" className="ml-auto" title={t('shell.collapseSidebar')} aria-label={t('shell.collapseSidebar')} onClick={onCollapse}>
          <PanelLeftClose />
        </Button>
      </header>
      <Actions onImport={actions.onImport} />
      <RowContexts documentMenu={actions.documentMenu} folderMenu={actions.folderMenu} drag={drag}>
      <div ref={scrollArea} className="min-h-0 flex-1 overflow-y-auto px-2 pt-1.5 pb-3">
        <FavoritesSection
          favorites={data.favorites}
          onOpenFile={openFavorite}
          onToggleFolder={tree.toggle}
          onTogglePin={actions.onTogglePin}
        />
        <hr className="mx-2 mt-3 mb-0.5 h-px border-none bg-line-2" />
        {inbox && <InboxRow inbox={inbox} onOpen={actions.onOpenInbox} />}
        <ProjectsSection {...shared} tree={tree} selectedId={selectedId} />
        <RecentsSection {...shared} recents={data.recents} loaded={data.recentsLoaded} now={now} />
      </div>
      </RowContexts>
      {drag.view && <DragGhost view={drag.view} ghost={drag.ghost} />}
      <SidebarFooter workspace={data.workspace} />
    </aside>
  )
}
