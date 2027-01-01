import { useContext } from 'react'
import { useDrawer } from '@/components/ui/drawer-context'
import { useSidebarState } from '@/components/ui/sidebar-state'
import type { Format } from '@/lib/bindings/Format'
import { CoverIndexContext } from '../coverIndex-context'
import { DocumentCover } from './DocumentCover'
import { TemplatePage } from './TemplatePage'

/** In Android's drawer the cover already makes a row of the touch target. */
export const COVER_ROW = 'drawer:py-[5px]'

// The sidebar stays mounted while hidden, as a column or as the drawer.
function useSidebarShown() {
  const drawer = useDrawer()
  const column = useSidebarState()
  return column.available ? column.open : drawer.open
}

type RowCoverProps = { id: string; name: string; format: Format | null }

// The preview in a sidebar row (Design/specs/03-sidebar.md, "Miniaturas"). It
// stays empty, at its size, while the library does not list the document; when
// the library failed, the template of the format stands in.
export function RowCover({ id, name, format }: RowCoverProps) {
  const { byId, failed } = useContext(CoverIndexContext)
  const document = byId.get(id)
  const shown = useSidebarShown()
  return (
    <span aria-hidden="true" className="flex h-[34px] w-6 shrink-0 flex-col justify-end overflow-hidden rounded-4">
      {document && <DocumentCover document={document} imageClassName="rounded-3" shown={shown} />}
      {!document && failed && format && <TemplatePage format={format} title={name} section={null} className="rounded-3" />}
    </span>
  )
}
