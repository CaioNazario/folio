import { useTranslation } from 'react-i18next'
import { NameDialog } from '@/components/ui/name-dialog'
import type { NamePrompt } from '@/lib/useNamePrompt'

// The name of a new project (Design/specs/04-home.md, "Ações rápidas").
export function NewProjectDialog({ prompt }: { prompt: NamePrompt }) {
  const { t } = useTranslation()
  return (
    <NameDialog
      open={prompt.asking}
      title={t('projects.new.title')}
      label={t('projects.new.name')}
      submitLabel={t('projects.new.create')}
      closeLabel={t('projects.new.close')}
      name={prompt.name}
      error={prompt.error}
      onNameChange={prompt.setName}
      onSubmit={prompt.submit}
      onClose={prompt.close}
    />
  )
}
