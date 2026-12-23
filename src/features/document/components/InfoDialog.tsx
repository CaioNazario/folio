import { useTranslation } from 'react-i18next'
import { Dialog } from '@/components/ui/dialog'
import { DocumentCover } from '@/features/library/components/DocumentCover'
import type { ConversionLink } from '@/lib/bindings/ConversionLink'
import type { DocumentProperties } from '@/lib/bindings/DocumentProperties'
import { ConversionBlock } from './ConversionBlock'
import { InfoDetails, type InfoFilter } from './InfoDetails'

type InfoDialogProps = {
  properties: DocumentProperties | null
  onClose: () => void
  onOpenDocument: (link: ConversionLink) => void
  onFilter: InfoFilter
}

// The information of a document: its cover beside what is known about it; on a
// narrow window the cover goes on top.
export function InfoDialog({ properties, onClose, onOpenDocument, onFilter }: InfoDialogProps) {
  const { t } = useTranslation()
  return (
    <Dialog
      bare
      open={properties !== null}
      onOpenChange={(open) => !open && onClose()}
      title={t('document.properties')}
      closeLabel={t('document.propertiesDialog.close')}
    >
      {properties && (
        <div className="grid min-h-0 overflow-y-auto min-[720px]:grid-cols-[9fr_11fr] min-[720px]:overflow-hidden">
          <DocumentCover
            id={properties.document.id}
            title={properties.title}
            format={properties.document.format}
            version={properties.document.modifiedAt}
            className="h-[260px] w-full justify-center rounded-none bg-surf-2 min-[720px]:h-full min-[720px]:min-h-[440px]"
          />
          <div className="flex min-h-0 flex-col gap-4 p-[26px] min-[720px]:max-h-[88vh] min-[720px]:overflow-y-auto">
            <InfoDetails properties={properties} onFilter={onFilter} />
            <ConversionBlock properties={properties} onOpen={onOpenDocument} />
          </div>
        </div>
      )}
    </Dialog>
  )
}
