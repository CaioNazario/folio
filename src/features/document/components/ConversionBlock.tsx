import { useTranslation } from 'react-i18next'
import type { ConversionLink } from '@/lib/bindings/ConversionLink'
import type { DocumentProperties } from '@/lib/bindings/DocumentProperties'
import { ConversionItem } from './ConversionItem'
import { PropertyNote, PropertySection } from './PropertyList'

type ConversionBlockProps = { properties: DocumentProperties; onOpen: (link: ConversionLink) => void }

// Where the document came from and what was converted from it.
export function ConversionBlock({ properties: { convertedFrom, derivatives }, onOpen }: ConversionBlockProps) {
  const { t } = useTranslation()
  const groups = [
    { label: t('document.propertiesDialog.convertedFrom'), links: convertedFrom ? [convertedFrom] : [] },
    { label: t('document.propertiesDialog.derivatives'), links: derivatives },
  ].filter((group) => group.links.length > 0)
  return (
    <PropertySection title={t('document.propertiesDialog.conversion')}>
      {groups.length === 0 && <PropertyNote>{t('document.propertiesDialog.noConversion')}</PropertyNote>}
      {groups.map((group) => (
        <div key={group.label} className="flex flex-col gap-1.5">
          <span className="text-meta text-tx-8">{group.label}</span>
          <ul aria-label={group.label} className="m-0 flex list-none flex-col gap-2.5 p-0">
            {group.links.map((link) => (
              <ConversionItem key={link.document.id} link={link} onOpen={onOpen} />
            ))}
          </ul>
        </div>
      ))}
    </PropertySection>
  )
}
