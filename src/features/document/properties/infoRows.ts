import type { TFunction } from 'i18next'
import type { DocumentProperties } from '@/lib/bindings/DocumentProperties'
import type { Metadata } from '@/lib/bindings/Metadata'
import type { useFormat } from '@/lib/i18n/useFormat'
import { languageName } from '@/features/library/useFacetOptions'
import { fullDate, metadataRows, present, type PropertyRow, row } from './propertyRows'

// The grid of the information window: the book's facts first, then the file's.
// A row without a value is left out.

type Formatter = ReturnType<typeof useFormat>

// Shown elsewhere in the window, or in rows of their own here.
const PLACED_EXTRA = ['publisher', 'language', 'description', 'chapters', 'layout']

export function extraString(metadata: Metadata | null, key: string): string | null {
  const value = metadata?.extra[key]
  return typeof value === 'string' && value.trim() !== '' ? value : null
}

function otherMetadata(metadata: Metadata): Metadata {
  const extra = Object.fromEntries(Object.entries(metadata.extra).filter(([key]) => !PLACED_EXTRA.includes(key)))
  return { ...metadata, title: null, author: null, subject: null, keywords: [], createdAt: null, modifiedAt: null, pages: null, extra }
}

function bookRows({ document, metadata }: DocumentProperties, t: TFunction, format: Formatter, locale: string) {
  const language = extraString(metadata, 'language')
  const published = document.format === 'epub' ? 'published' : 'createdInDocument'
  const photo = document.format === 'jpeg' || document.format === 'png'
  return [
    row(t('document.propertiesDialog.publisher'), extraString(metadata, 'publisher')),
    row(t(`document.propertiesDialog.${published}`), fullDate(format, metadata?.createdAt ?? null, photo)),
    row(t('document.propertiesDialog.language'), language && languageName(language, locale)),
    row(t('document.propertiesDialog.format'), t(`document.formats.${document.format}`)),
    row(t('document.propertiesDialog.size'), format.size(document.size)),
    row(t('document.propertiesDialog.pages'), metadata?.pages == null ? null : format.number(metadata.pages)),
  ]
}

function fileRows({ document, location, metadata }: DocumentProperties, t: TFunction, format: Formatter) {
  return [
    row(t('document.propertiesDialog.project'), location[0]),
    row(t('document.propertiesDialog.modified'), fullDate(format, document.modifiedAt)),
    row(t('document.propertiesDialog.location'), location.length > 1 ? location.join(' / ') : null),
    row(t('document.propertiesDialog.name'), document.name),
    row(t('document.propertiesDialog.created'), fullDate(format, document.createdAt)),
    row(t('document.propertiesDialog.documentModified'), fullDate(format, metadata?.modifiedAt ?? null)),
  ]
}

export function infoRows(properties: DocumentProperties, t: TFunction, format: Formatter, locale: string): PropertyRow[] {
  const { metadata } = properties
  const others = metadata ? metadataRows(otherMetadata(metadata), t, format) : []
  return [...present([...bookRows(properties, t, format, locale), ...fileRows(properties, t, format)]), ...others]
}
