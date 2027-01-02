import type { Dispatch, ReactNode, SetStateAction } from 'react'
import { useTranslation } from 'react-i18next'
import { ArrowLeft } from 'lucide-react'
import { Button } from '@/components/ui/button'
import { useDrawer } from '@/components/ui/drawer-context'
import { MenuButton } from '@/components/ui/menu-button'
import { SidebarButton } from '@/components/ui/sidebar-button'
import type { PageStore } from '../paged/pageStore'
import { cn } from '@/lib/utils'
import type { DocumentActions, OpenDocument } from '../types'
import { ConvertMenu } from './ConvertMenu'
import { MoreMenu } from './MoreMenu'
import { FullscreenButton } from './FullscreenButton'
import { PageField } from './PageField'

export type OpenMenu = 'convert' | 'more' | null

function nextMenu(current: OpenMenu, menu: Exclude<OpenMenu, null>, open: boolean): OpenMenu {
  if (open) return menu
  return current === menu ? null : current
}

type DocumentHeaderProps = {
  document: OpenDocument
  pages: PageStore
  /** Takes the element where the controls of the format are drawn. */
  formatSlot: (element: HTMLElement | null) => void
  actions: DocumentActions
  openMenu: OpenMenu
  onOpenMenu: Dispatch<SetStateAction<OpenMenu>>
  /** Replace Converter and Mais, as for a file of the inbox. */
  controls?: ReactNode
  /** In fullscreen the header is over the document, with the drawer button and this exit (Design/specs/14-fullscreen.md). */
  onExitFullscreen?: () => void
}

// Header (Design/specs/05-document-view.md, 5.1), which is also the top bar
// of Android's drawer layout (12-android.md, "Visualização de documento"). The
// name sits in the middle of the bar, and shrinks before anything else.
// Converter and Mais are mutually exclusive: opening one closes the other.
// Closing a menu only clears the state while it is still the open one, since
// the outside click that closes it may land after the other menu opened.
export function DocumentHeader({ document, pages, formatSlot, actions, openMenu, onOpenMenu, controls, onExitFullscreen }: DocumentHeaderProps) {
  const overlay = onExitFullscreen !== undefined
  return (
    <header
      className={cn(
        '@container/bar grid h-[58px] shrink-0 grid-cols-[1fr_minmax(0,auto)_1fr] items-center gap-3 border-b border-line-3 px-3 drawer:flex drawer:h-14 drawer:gap-1 drawer:px-2',
        // Over the document, the drawer button sits where Android's top bar has it.
        overlay && 'pl-2',
      )}
    >
      <div className="flex items-center gap-1.5 drawer:gap-1">
        <MenuButton always={overlay} />
        <SidebarButton always />
        {!overlay && <BackButton onBack={actions.onBack} />}
      </div>
      <DocumentTitle document={document} />
      <div className="flex items-center justify-end gap-1.5 drawer:ml-auto drawer:shrink-0">
        {/* The controls of the format; fullscreen has none (14-fullscreen.md). */}
        {!overlay && <PageField store={pages} />}
        {!overlay && <div ref={formatSlot} className="contents" />}
        {controls ?? <DocumentMenus document={document} actions={actions} openMenu={openMenu} onOpenMenu={onOpenMenu} />}
        {onExitFullscreen && <FullscreenButton fullscreen onToggle={onExitFullscreen} />}
      </div>
    </header>
  )
}

// "Voltar"; in Android's drawer layout the system's back does it (12-android.md).
function BackButton({ onBack }: { onBack: () => void }) {
  const { t } = useTranslation()
  if (useDrawer().enabled) return null
  return (
    <Button variant="icon" data-leaves-document aria-label={t('document.back')} title={t('document.back')} onClick={onBack} className="[&_svg]:size-[18px]">
      <ArrowLeft aria-hidden="true" />
    </Button>
  )
}

// The name, centred by an empty column that mirrors the badge beside it.
function DocumentTitle({ document }: { document: OpenDocument }) {
  const { t } = useTranslation()
  return (
    <div className="grid min-w-0 grid-cols-[1fr_minmax(0,auto)_1fr] items-center drawer:flex drawer:flex-1">
      <h1 className="col-start-2 m-0 truncate text-ui leading-[21px] font-bold text-tx-1">{document.name}</h1>
      {document.derived && (
        <span className="ml-1.5 justify-self-start rounded-8 bg-surf-4 px-[5px] py-0.5 text-micro text-tx-1 drawer:hidden">
          {t('document.derived')}
        </span>
      )}
    </div>
  )
}

// Converter and Mais of a document of the workspace.
function DocumentMenus({ document, actions, openMenu, onOpenMenu }: Pick<DocumentHeaderProps, 'document' | 'actions' | 'openMenu' | 'onOpenMenu'>) {
  const toggle = (menu: Exclude<OpenMenu, null>) => (open: boolean) =>
    onOpenMenu((current) => nextMenu(current, menu, open))
  return (
    <>
      <ConvertMenu
        conversions={document.conversions}
        open={openMenu === 'convert'}
        onOpenChange={toggle('convert')}
        onConvert={actions.onConvert}
      />
      <MoreMenu
        {...actions}
        title={document.name}
        open={openMenu === 'more'}
        onOpenChange={toggle('more')}
        onOpenConvert={document.conversions.length > 0 ? () => onOpenMenu('convert') : null}
      />
    </>
  )
}
