import { pinKey } from '../sidebarData'
import type { SidebarActions, TreeLevel, TreeView } from '../types'
import { DocumentContextMenu } from './DocumentContextMenu'
import { FileRow } from './FileRow'
import { FolderBranch } from './FolderBranch'

export type TreeLevelProps = Pick<SidebarActions, 'onOpenDocument' | 'onTogglePin'> & {
  level: TreeLevel
  tree: TreeView
  pinnedKeys: ReadonlySet<string>
  selectedId: string | null
}

// One level of the tree: folders (each expanding into a guided child level,
// FolderBranch), then documents.
export function TreeLevelView(props: TreeLevelProps) {
  const { level, pinnedKeys, selectedId, onOpenDocument, onTogglePin } = props
  return (
    <>
      {level.folders.map((folder) => (
        <FolderBranch key={folder.key} {...props} folder={folder} />
      ))}
      {level.documents.map((document) => {
        const pin = { pinned: pinnedKeys.has(pinKey({ kind: 'document', id: document.id })), onToggle: () => onTogglePin({ kind: 'document', id: document.id }) }
        return (
          <DocumentContextMenu key={document.id} document={document} pin={pin}>
            <FileRow
              document={document}
              selected={document.id === selectedId}
              pinned={pin.pinned}
              onOpen={() => onOpenDocument({ id: document.id, name: document.name })}
              onTogglePin={pin.onToggle}
            />
          </DocumentContextMenu>
        )
      })}
    </>
  )
}
