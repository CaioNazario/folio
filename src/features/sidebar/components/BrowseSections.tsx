import type { SidebarActions, SidebarData, SidebarInbox, SidebarTrash, TreeView } from '../types'
import { FavoritesSection } from './FavoritesSection'
import { InboxRow } from './InboxRow'
import { ProjectsSection } from './ProjectsSection'
import { RecentsSection } from './RecentsSection'
import { TrashNavRow } from './TrashNavRow'

type BrowseSectionsProps = {
  data: SidebarData
  tree: TreeView
  inbox: SidebarInbox | null
  trash?: SidebarTrash
  actions: Pick<SidebarActions, 'onOpenDocument' | 'onTogglePin' | 'onOpenInbox' | 'onOpenTrash'>
  pinnedKeys: ReadonlySet<string>
  selectedId: string | null
  now: Date
}

// What the scroll area lists while no search is on (Design/specs/03-sidebar.md,
// 3.3): Favoritos, Entrada, Lixeira, Projetos and Recentes.
export function BrowseSections({ data, tree, inbox, trash, actions, pinnedKeys, selectedId, now }: BrowseSectionsProps) {
  const shared = { pinnedKeys, onOpenDocument: actions.onOpenDocument, onTogglePin: actions.onTogglePin }
  return (
    <>
      <FavoritesSection
        favorites={data.favorites}
        onOpenFile={(id, name) => actions.onOpenDocument({ id, name })}
        onToggleFolder={tree.toggle}
        onTogglePin={actions.onTogglePin}
      />
      <hr className="mx-2 mt-3 mb-0.5 h-px border-none bg-line-2" />
      {inbox && <InboxRow inbox={inbox} onOpen={actions.onOpenInbox} />}
      {trash && <TrashNavRow trash={trash} onOpen={actions.onOpenTrash} />}
      <ProjectsSection {...shared} tree={tree} selectedId={selectedId} />
      <RecentsSection {...shared} recents={data.recents} loaded={data.recentsLoaded} now={now} />
    </>
  )
}
