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
}

// What the scroll area lists while no search is on (Design/specs/03-sidebar.md,
// 3.3): Entrada, Lixeira, Favoritos, Projetos and Recentes.
export function BrowseSections({ data, tree, inbox, trash, actions, pinnedKeys, selectedId }: BrowseSectionsProps) {
  const shared = { pinnedKeys, onOpenDocument: actions.onOpenDocument, onTogglePin: actions.onTogglePin }
  return (
    <>
      {inbox && <InboxRow inbox={inbox} onOpen={actions.onOpenInbox} />}
      {trash && <TrashNavRow trash={trash} onOpen={actions.onOpenTrash} />}
      <FavoritesSection
        favorites={data.favorites}
        onOpenFile={(id, name) => actions.onOpenDocument({ id, name })}
        onToggleFolder={tree.toggle}
        onTogglePin={actions.onTogglePin}
      />
      <ProjectsSection {...shared} tree={tree} selectedId={selectedId} />
      <RecentsSection {...shared} recents={data.recents} loaded={data.recentsLoaded} />
    </>
  )
}
