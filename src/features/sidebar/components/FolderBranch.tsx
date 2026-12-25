import { useTranslation } from 'react-i18next'
import { cn } from '@/lib/utils'
import type { TreeFolder } from '../types'
import { useCollapse } from '../useCollapse'
import { FolderContextMenu } from './FolderContextMenu'
import { ProjectRow } from './ProjectRow'
import { TreeLevelView, type TreeLevelProps } from './TreeLevelView'

type FolderBranchProps = TreeLevelProps & { folder: TreeFolder }

// A folder of the tree and, while open, its guided child level, which grows
// and shrinks in height as the folder opens and closes.
export function FolderBranch(props: FolderBranchProps) {
  const { folder, tree, pinnedKeys, onTogglePin } = props
  const { t } = useTranslation()
  const open = tree.openKeys.has(folder.key)
  const collapse = useCollapse(open)
  const children = tree.children.get(folder.key)
  const pin = { pinned: pinnedKeys.has(folder.key), onToggle: () => onTogglePin({ kind: 'folder', path: folder.path }) }
  return (
    <div>
      <FolderContextMenu folder={folder} pin={pin}>
        <ProjectRow folder={folder} open={open} pinned={pin.pinned} onToggle={() => tree.toggle(folder)} onTogglePin={pin.onToggle} />
      </FolderContextMenu>
      {collapse.mounted && (
        <div
          inert={!collapse.expanded}
          className={cn(
            'grid transition-[grid-template-rows,opacity] duration-320 ease-folio motion-reduce:transition-none',
            collapse.expanded ? 'grid-rows-[1fr] opacity-100' : 'grid-rows-[0fr] opacity-0',
          )}
        >
          {/* This clips the rows' focus outline, so here it sits inside them. */}
          <div className="min-h-0 overflow-hidden [&_button:focus-visible]:-outline-offset-2">
            {/* The guide and its padding add up to the 14px of a level. */}
            <div className="border-l border-line-3 pl-[13px]">
              {folder.otherWorkspace && <p className="m-0 px-[11px] py-[5px] text-meta text-tx-8">{t('sidebar.otherWorkspace')}</p>}
              {children && <TreeLevelView {...props} level={children} />}
            </div>
          </div>
        </div>
      )}
    </div>
  )
}
