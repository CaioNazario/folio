import { useTranslation } from 'react-i18next'
import { NameDialog } from '@/components/ui/name-dialog'
import type { NamePrompt } from '@/lib/useNamePrompt'

type RenameDocumentDialogProps = { prompt: NamePrompt; extension: string }

// Renaming a document (Design/specs/05-document-view.md, 5.3): the
// extension shows after the field and does not change.
export function RenameDocumentDialog({ prompt, extension }: RenameDocumentDialogProps) {
  const { t } = useTranslation()
  return (
    <NameDialog
      open={prompt.asking}
      title={t('document.renameDialog.title')}
      label={t('document.renameDialog.name')}
      submitLabel={t('document.renameDialog.submit')}
      closeLabel={t('document.renameDialog.close')}
      name={prompt.name}
      suffix={extension}
      error={prompt.error}
      onNameChange={prompt.setName}
      onSubmit={prompt.submit}
      onClose={prompt.close}
    />
  )
}
