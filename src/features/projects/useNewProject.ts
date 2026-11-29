import { useTranslation } from 'react-i18next'
import { useToast } from '@/components/ui/toast-context'
import { useNamePrompt } from '@/lib/useNamePrompt'
import { createProject } from './api'

// "Novo projeto" (Design/specs/04-home.md): asks the name and creates the
// project at the workspace root.
export function useNewProject(onCreated: () => void) {
  const { t } = useTranslation()
  const { show } = useToast()
  return useNamePrompt(createProject, (_path, name) => {
    show(t('projects.created', { name }))
    onCreated()
  })
}
