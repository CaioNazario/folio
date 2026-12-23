import type { Dispatch, ReactNode, SetStateAction } from 'react'
import { useTranslation } from 'react-i18next'
import { MenuButton } from '@/components/ui/menu-button'
import { cn } from '@/lib/utils'
import type { DocumentActions, OpenDocument } from '../types'
import { ConvertMenu } from './ConvertMenu'
import { MoreMenu } from './MoreMenu'
import { FullscreenButton } from './FullscreenButton'
import { HeaderNavigationButtons } from './HeaderNavigationButtons'

export type OpenMenu = 'convert' | 'more' | null

function nextMenu(current: OpenMenu, menu: Exclude<OpenMenu, null>, open: boolean): OpenMenu {
  if (open) return menu
  return current === menu ? null : current
}

type DocumentHeaderProps = {
  document: OpenDocument
  actions: DocumentActions
  openMenu: OpenMenu
  onOpenMenu: Dispatch<SetStateAction<OpenMenu>>
  /** Replace Converter and Mais, as for a file of the inbox. */
  controls?: ReactNode
  /** Where the stage puts its page controls. */
  slotRef: (slot: HTMLElement | null) => void
  /** In fullscreen the header is over the document, with the drawer button and this exit (Design/specs/14-fullscreen.md). */
  onExitFullscreen?: () => void
}

// Header (Design/specs/05-document-view.md, 5.1), which is also the top bar
// of Android's drawer layout (12-android.md, "Visualização de documento"). Converter and Mais are
// mutually exclusive: opening one closes the other. Closing a menu only clears
// the state while it is still the open one, since the outside click that
// closes it may land after the other menu opened.
export function DocumentHeader({ document, actions, openMenu, onOpenMenu, controls, slotRef, onExitFullscreen }: DocumentHeaderProps) {
  const { t } = useTranslation()
  const overlay = onExitFullscreen !== undefined
  return (
    <header
      className={cn(
        'grid h-14 shrink-0 grid-cols-[1fr_minmax(0,auto)_1fr] items-center gap-3 border-b border-line-3 px-3 drawer:gap-1 drawer:px-2',
        overlay && 'bg-bg',
      )}
    >
      <div className="flex gap-1.5">
        <MenuButton always={overlay} />
        {!overlay && <HeaderNavigationButtons />}
      </div>
      <div className="flex min-w-0 items-center justify-center gap-[9px]">
        <h1 className="m-0 truncate text-heading font-semibold tracking-[-0.005em] text-tx-1">{document.name}</h1>
        {document.derived && (
          <span className="shrink-0 rounded-8 bg-surf-4 px-[5px] py-0.5 tabular-nums text-micro text-tx-1 drawer:hidden">
            {t('document.derived')}
          </span>
        )}
      </div>
      <div className="flex items-center justify-end gap-1.5">
        <div ref={slotRef} className="flex items-center gap-1.5 empty:hidden" />
        {controls ?? <DocumentMenus document={document} actions={actions} openMenu={openMenu} onOpenMenu={onOpenMenu} />}
        {onExitFullscreen && <FullscreenButton fullscreen onToggle={onExitFullscreen} />}
      </div>
    </header>
  )
}

// Converter and Mais of a document of the workspace.
function DocumentMenus({ document, actions, openMenu, onOpenMenu }: Omit<DocumentHeaderProps, 'controls' | 'slotRef' | 'onExitFullscreen'>) {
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
