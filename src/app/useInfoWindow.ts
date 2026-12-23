import type { InfoFilter } from '@/features/document/components/InfoDetails'
import { useProperties } from '@/features/document/properties/useProperties'
import type { DocumentRef } from '@/features/sidebar/types'
import type { ConversionLink } from '@/lib/bindings/ConversionLink'

type Targets = { openDocument: (document: DocumentRef) => void; goHome: () => void; showOnly: InfoFilter }

// The information window of a document and where its links lead.
export function useInfoWindow({ openDocument, goHome, showOnly }: Targets) {
  const { properties, open, close } = useProperties()
  const onOpenDocument = ({ document: { id, name } }: ConversionLink) => {
    close()
    openDocument({ id, name })
  }
  const onFilter: InfoFilter = (facet, value) => {
    close()
    showOnly(facet, value)
    goHome()
  }
  return { open, dialog: { properties, onClose: close, onOpenDocument, onFilter } }
}
