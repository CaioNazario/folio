import { useTranslation } from 'react-i18next'
import { Button } from '@/components/ui/button'

// "Mostrar na pasta" of the stage states (see `showInFolderAction`).
export function ShowInFolderButton({ onClick }: { onClick: () => void }) {
  const { t } = useTranslation()
  return <Button onClick={onClick}>{t('document.showInFolder')}</Button>
}
