import { useTranslation } from 'react-i18next'
import { pinKey } from '../sidebarData'
import type { SidebarActions, TreeLevel, TreeView } from '../types'
import { DocumentContextMenu } from './DocumentContextMenu'
import { FileRow } from './FileRow'
import { FolderContextMenu } from './FolderContextMenu'
import { ProjectRow } from './ProjectRow'

export type TreeLevelProps = Pick<SidebarActions, 'onOpenDocument' | 'onTogglePin'> & {
  level: TreeLevel
  tree: TreeView
  pinnedKeys: ReadonlySet<string>
  selectedId: string | null
}

// One level of the tree: folders (expanding into a guided child level), then
// documents.
export function TreeLevelView(props: TreeLevelProps) {
  const { level, tree, pinnedKeys, selectedId, onOpenDocument, onTogglePin } = props
  const { t } = useTranslation()
  return (
    <>
      {level.folders.map((folder) => {
        const open = tree.openKeys.has(folder.key)
        const children = tree.children.get(folder.key)
        const pin = { pinned: pinnedKeys.has(folder.key), onToggle: () => onTogglePin({ kind: 'folder', path: folder.path }) }
        return (
          <div key={folder.key}>
            <FolderContextMenu folder={folder} pin={pin}>
              <ProjectRow folder={folder} open={open} pinned={pin.pinned} onToggle={() => tree.toggle(folder)} onTogglePin={pin.onToggle} />
            </FolderContextMenu>
            {open && (
              <div className="ml-[7px] border-l border-line-3 pl-px">
                {folder.otherWorkspace && <p className="m-0 py-[5px] pl-[25px] text-[12px] text-tx-8">{t('sidebar.otherWorkspace')}</p>}
                {children && <TreeLevelView {...props} level={children} />}
              </div>
            )}
          </div>
        )
      })}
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
