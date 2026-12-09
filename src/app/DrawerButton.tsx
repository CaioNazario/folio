import { Menu } from 'lucide-react'
import { useTranslation } from 'react-i18next'
import { useDrawer } from '@/components/ui/drawer-context'

// The button that opens the drawer over the document in fullscreen (Design/specs/14-fullscreen.md,
// "Botão da gaveta"). It sits above the top strip of the Folio bars (z-20) and under the drawer (z-35).
export function DrawerButton() {
  const { t } = useTranslation()
  const drawer = useDrawer()
  return (
    <button
      type="button"
      aria-label={t('shell.openMenu')}
      title={t('shell.openMenu')}
      aria-expanded={drawer.open}
      onClick={drawer.show}
      className="fixed top-2 left-2 z-30 flex size-9 cursor-pointer items-center justify-center rounded-12 bg-pop text-tx-3 shadow-pop hover:bg-hover-3 android:top-[calc(8px+env(safe-area-inset-top))] android:left-[calc(8px+env(safe-area-inset-left))] android:size-11 [&_svg]:size-[18px] android:[&_svg]:size-5"
    >
      <Menu aria-hidden="true" />
    </button>
  )
}
