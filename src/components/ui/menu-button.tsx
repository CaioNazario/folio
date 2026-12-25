import { Menu } from 'lucide-react'
import { useTranslation } from 'react-i18next'
import { Button } from './button'
import { useDrawer } from './drawer-context'

// "Abrir menu", at the start of the top bar (Design/specs/12-android.md,
// "Shell"): opens the sidebar drawer. Nothing outside the drawer layout,
// unless `always`: the header over the document in fullscreen has it on every
// platform (Design/specs/14-fullscreen.md, "Cabeçalho por cima").
export function MenuButton({ always = false }: { always?: boolean }) {
  const { t } = useTranslation()
  const drawer = useDrawer()
  if (!drawer.enabled && !always) return null
  return (
    <Button
      variant="icon"
      aria-label={t('shell.openMenu')}
      title={t('shell.openMenu')}
      aria-expanded={drawer.open}
      onClick={drawer.show}
      className="size-11 text-tx-1 [&_svg]:size-5"
    >
      <Menu aria-hidden="true" />
    </Button>
  )
}
