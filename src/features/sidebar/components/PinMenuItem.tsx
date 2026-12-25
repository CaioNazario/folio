import { Pin } from 'lucide-react'
import { useTranslation } from 'react-i18next'
import { ContextMenuItem } from '@/components/ui/context-menu'
import { useDrawer } from '@/components/ui/drawer-context'

/** A row's favorite state, for its menu. */
export type RowPin = { pinned: boolean; onToggle: () => void }

// The favorite item at the top of a row's menu in Android's drawer, where the
// pin button has no hover to show it (Design/specs/12-android.md, "Toque").
// The desktop keeps the pin button only.
export function PinMenuItem({ pin }: { pin?: RowPin }) {
  const { t } = useTranslation()
  const touch = useDrawer().enabled
  if (!pin || !touch) return null
  return (
    <ContextMenuItem onSelect={pin.onToggle}>
      <Pin aria-hidden="true" />
      {pin.pinned ? t('sidebar.pin.remove') : t('sidebar.pin.add')}
    </ContextMenuItem>
  )
}
