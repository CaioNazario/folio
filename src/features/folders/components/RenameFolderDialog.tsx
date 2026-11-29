import { useTranslation } from 'react-i18next'
import { NameDialog } from '@/components/ui/name-dialog'
import type { NamePrompt } from '@/lib/useNamePrompt'

// Renaming a project or folder (Design/specs/03-sidebar.md, "Menu de pasta").
export function RenameFolderDialog({ prompt }: { prompt: NamePrompt }) {
  const { t } = useTranslation()
  return (
    <NameDialog
      open={prompt.asking}
      title={t('folders.renameDialog.title')}
      label={t('folders.renameDialog.name')}
      submitLabel={t('folders.renameDialog.submit')}
      closeLabel={t('folders.renameDialog.close')}
      name={prompt.name}
      error={prompt.error}
      onNameChange={prompt.setName}
      onSubmit={prompt.submit}
      onClose={prompt.close}
    />
  )
}
