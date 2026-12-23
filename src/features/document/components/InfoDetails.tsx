import { Tag, User } from 'lucide-react'
import type { ReactNode } from 'react'
import { useTranslation } from 'react-i18next'
import { Button } from '@/components/ui/button'
import type { DocumentProperties } from '@/lib/bindings/DocumentProperties'
import { useFormat } from '@/lib/i18n/useFormat'
import { extraString, infoRows } from '../properties/infoRows'
import { metadataNote, metadataRows } from '../properties/propertyRows'
import { PropertyNote, PropertyRows } from './PropertyList'

export type InfoFilter = (facet: 'author' | 'subject', value: string) => void

type InfoProps = { properties: DocumentProperties; onFilter: InfoFilter }

// A value that opens the library filtered by it.
function FilterChip({ icon, label, onClick }: { icon: ReactNode; label: string; onClick: () => void }) {
  return (
    <Button onClick={onClick} className="h-auto max-w-full py-1.5">
      {icon}
      <span className="truncate">{label}</span>
    </Button>
  )
}

// Why the document's own metadata is missing, when it is.
function MetadataMissing({ properties: { document, metadata } }: { properties: DocumentProperties }) {
  const { t } = useTranslation()
  const format = useFormat()
  const note = metadataNote(document, metadata, metadata ? metadataRows(metadata, t, format) : [])
  if (!note) return null
  const notes = {
    invalid: t('document.stage.invalid', { format: document.format.toUpperCase() }),
    protected: t('document.propertiesDialog.protected'),
    drm: t('document.propertiesDialog.drm'),
    unreadable: t('document.propertiesDialog.unreadable'),
    noMetadata: t('document.propertiesDialog.noMetadata'),
  }
  return <PropertyNote>{notes[note]}</PropertyNote>
}

export function InfoDetails({ properties, onFilter }: InfoProps) {
  const { t, i18n } = useTranslation()
  const format = useFormat()
  const { title, subjects, metadata } = properties
  const author = metadata?.author
  const description = extraString(metadata, 'description')
  return (
    <>
      <div className="flex flex-col items-start gap-2 pr-8">
        <h2 className="m-0 text-heading font-semibold break-words text-tx-1">{title}</h2>
        {author && <FilterChip icon={<User size={14} aria-hidden="true" />} label={author} onClick={() => onFilter('author', author)} />}
      </div>
      {description && <p className="m-0 text-ui break-words text-tx-4">{description}</p>}
      <PropertyRows rows={infoRows(properties, t, format, i18n.language)} />
      <MetadataMissing properties={properties} />
      {subjects.length > 0 && (
        <div className="flex flex-wrap gap-1.5">
          {subjects.map((subject) => (
            <FilterChip key={subject} icon={<Tag size={14} aria-hidden="true" />} label={subject} onClick={() => onFilter('subject', subject)} />
          ))}
        </div>
      )}
    </>
  )
}
