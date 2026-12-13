import { useTranslation } from 'react-i18next'
import { useDrawer } from '@/components/ui/drawer-context'
import { MenuButton } from '@/components/ui/menu-button'

type TopBarProps = { inbox: boolean; recents: boolean; trash?: boolean }

function useTitle({ inbox, recents, trash }: TopBarProps): string {
  const { t } = useTranslation()
  if (inbox) return t('inbox.title')
  if (trash) return t('trash.title')
  if (recents) return t('home.allRecents')
  return t('home.title')
}

// The top bar of the drawer layout over the Home, the inbox and the recents
// (Design/specs/12-android.md, "Shell"): "Abrir menu" and the view's title.
// The document view, and the preview of an inbox file, have their own, in the
// document header.
export function TopBar(props: TopBarProps) {
  const title = useTitle(props)
  if (!useDrawer().enabled) return null
  return (
    <header className="flex h-14 shrink-0 items-center gap-1 border-b border-line-3 bg-bg px-2">
      <MenuButton />
      <span className="min-w-0 flex-1 truncate text-heading font-semibold text-tx-1">{title}</span>
    </header>
  )
}
