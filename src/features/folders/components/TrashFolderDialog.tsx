import { useTranslation } from 'react-i18next'
import { Button } from '@/components/ui/button'
import { Dialog } from '@/components/ui/dialog'
import type { FolderRef } from '@/features/sidebar/types'

type TrashFolderDialogProps = { folder: FolderRef | null; onConfirm: () => void; onClose: () => void }

// Confirms sending a project or folder, with everything inside, to the trash
// (Design/specs/03-sidebar.md, "Menu de pasta").
export function TrashFolderDialog({ folder, onConfirm, onClose }: TrashFolderDialogProps) {
  const { t } = useTranslation()
  return (
    <Dialog open={folder !== null} onOpenChange={(open) => !open && onClose()} title={t('folders.trashDialog.title')} closeLabel={t('folders.trashDialog.close')}>
      <div className="flex flex-col gap-3">
        <p className="m-0 text-[13px] leading-[1.45] text-tx-3">{t('folders.trashDialog.body', { name: folder?.name ?? '' })}</p>
        <Button variant="danger" className="self-end" onClick={onConfirm}>
          {t('folders.trashDialog.confirm')}
        </Button>
      </div>
    </Dialog>
  )
}
