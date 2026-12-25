import { useTranslation } from 'react-i18next'
import { EmptyNote } from './EmptyNote'
import { SidebarHeading } from './SidebarHeading'
import { TreeLevelView, type TreeLevelProps } from './TreeLevelView'

// Project tree (Design/specs/03-sidebar.md, "Projetos").
export function ProjectsSection(props: Omit<TreeLevelProps, 'level'>) {
  const { t } = useTranslation()
  const { root, loaded } = props.tree
  const empty = loaded && root.folders.length === 0 && root.documents.length === 0
  return (
    <section aria-labelledby="sidebar-projects">
      <SidebarHeading id="sidebar-projects">{t('sidebar.projects')}</SidebarHeading>
      {empty && <EmptyNote>{t('sidebar.projectsEmpty')}</EmptyNote>}
      <TreeLevelView {...props} level={root} />
    </section>
  )
}
