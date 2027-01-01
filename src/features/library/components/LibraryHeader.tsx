import { ArrowLeftRight, FolderPlus } from 'lucide-react'
import { useTranslation } from 'react-i18next'
import { Button } from '@/components/ui/button'
import { SidebarButton } from '@/components/ui/sidebar-button'

type LibraryHeaderProps = { onConvert: () => void; onNewProject: () => void }

// The title of the Home and its actions, which wrap below it when they do not
// fit (Design/specs/04-home.md, "Cabeçalho").
export function LibraryHeader({ onConvert, onNewProject }: LibraryHeaderProps) {
  const { t } = useTranslation()
  const newProject = t('home.actions.newProject.title')
  return (
    <div className="mb-[18px] flex flex-wrap items-center gap-2.5">
      <SidebarButton />
      <h1 className="m-0 flex-1 text-display font-semibold tracking-[-0.01em] text-tx-1">{t('home.title')}</h1>
      <Button onClick={onConvert}>
        <ArrowLeftRight aria-hidden="true" />
        {t('document.convert')}
      </Button>
      <Button variant="icon" aria-label={newProject} title={newProject} onClick={onNewProject}>
        <FolderPlus aria-hidden="true" />
      </Button>
    </div>
  )
}
