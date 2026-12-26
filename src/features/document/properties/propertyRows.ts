import type { TFunction } from 'i18next'
import type { Document } from '@/lib/bindings/Document'
import type { DocumentProperties } from '@/lib/bindings/DocumentProperties'
import type { Metadata } from '@/lib/bindings/Metadata'
import type { JsonValue } from '@/lib/bindings/serde_json/JsonValue'
import type { useFormat } from '@/lib/i18n/useFormat'

// The rows of the Properties dialog (Design/specs/05-document-view.md, 5.6).
// A row without a value is left out.

export type PropertyRow = { label: string; value: string; numeric: boolean }

type Formatter = ReturnType<typeof useFormat>

// The keys Folio keeps for itself in `extra` (specs/04): never shown.
const OWN_PREFIX = 'folio:'
const KNOWN_EXTRA = ['creator', 'producer', 'version', 'comments', 'revision', 'camera', 'columns', 'separator', 'encoding', 'header', 'rows', 'sheets', 'publisher', 'language', 'description', 'chapters', 'layout'] as const
type KnownExtra = (typeof KNOWN_EXTRA)[number]

function row(label: string, value: string | null, numeric = false): PropertyRow | null {
  return value ? { label, value, numeric } : null
}

function present(rows: (PropertyRow | null)[]): PropertyRow[] {
  return rows.filter((item): item is PropertyRow => item !== null)
}

function fullDate(format: Formatter, ms: number | null, utc = false): string | null {
  if (ms === null) return null
  return utc ? format.fullDateTimeUtc(new Date(ms)) : format.fullDateTime(new Date(ms))
}

// "4032 × 3024", from the image's `extra.width` and `extra.height`.
function dimensions(extra: Metadata['extra'], format: Formatter): string | null {
  const { width, height } = extra
  if (typeof width !== 'number' || typeof height !== 'number') return null
  return `${format.number(width)} × ${format.number(height)}`
}

const IMAGE_SIZE_KEYS = ['width', 'height']

export function fileRows({ document, location }: DocumentProperties, t: TFunction, format: Formatter): PropertyRow[] {
  return present([
    row(t('document.propertiesDialog.name'), document.name),
    row(t('document.propertiesDialog.location'), location.length > 0 ? location.join(' / ') : t('document.propertiesDialog.root')),
    row(t('document.propertiesDialog.format'), t(`document.formats.${document.format}`)),
    row(t('document.propertiesDialog.size'), format.size(document.size), true),
    row(t('document.propertiesDialog.created'), fullDate(format, document.createdAt), true),
    row(t('document.propertiesDialog.modified'), fullDate(format, document.modifiedAt), true),
  ])
}

// `photo`: an image, whose date is shown without a time zone conversion.
export function metadataRows(metadata: Metadata, t: TFunction, format: Formatter, photo = false): PropertyRow[] {
  const pages = metadata.pages === null ? null : format.number(metadata.pages)
  return present([
    row(t('document.propertiesDialog.title'), metadata.title),
    row(t('document.propertiesDialog.author'), metadata.author),
    row(t('document.propertiesDialog.subject'), metadata.subject),
    row(t('document.propertiesDialog.keywords'), metadata.keywords.join(', ')),
    row(t('document.propertiesDialog.created'), fullDate(format, metadata.createdAt, photo), true),
    row(t('document.propertiesDialog.modified'), fullDate(format, metadata.modifiedAt), true),
    row(t('document.propertiesDialog.dimensions'), dimensions(metadata.extra, format), true),
    row(t('document.propertiesDialog.pages'), pages, true),
    ...Object.entries(metadata.extra)
      .filter(([key]) => !IMAGE_SIZE_KEYS.includes(key) && !key.startsWith(OWN_PREFIX))
      .map(([key, value]) => row(extraLabel(key, t), extraValue(key, value, t, format))),
  ])
}

// Known fields get a translated label; the rest (an MD front matter's) keep
// their own name.
function extraLabel(key: string, t: TFunction): string {
  const known = (KNOWN_EXTRA as readonly string[]).includes(key)
  return known ? t(`document.propertiesDialog.extra.${key as KnownExtra}`) : key
}

const TABLE_KEYS = ['columns', 'separator', 'encoding', 'header', 'rows', 'sheets', 'chapters']

// The table fields of a CSV (specs/12-tabelas.md, "Metadados"): the counts are
// formatted and the enums and the flag are translated.
function extraValue(key: string, value: JsonValue, t: TFunction, format: Formatter): string | null {
  if (typeof value === 'number' && TABLE_KEYS.includes(key)) return format.number(value)
  if (key === 'layout' && typeof value === 'string') return t(`document.propertiesDialog.layouts.${value as 'fixed'}`, { defaultValue: value })
  if (key === 'header' && typeof value === 'boolean') return t(value ? 'table.yes' : 'table.no')
  if (key === 'separator' && typeof value === 'string') return t(`table.separators.${value as 'Comma'}`, { defaultValue: value })
  if (key === 'encoding' && typeof value === 'string') return t(`table.encodings.${value as 'Utf8'}`, { defaultValue: value })
  return extraText(value)
}

function extraText(value: JsonValue): string | null {
  if (value === null) return null
  if (Array.isArray(value)) return value.map(extraText).filter(Boolean).join(', ')
  if (typeof value === 'object') return JSON.stringify(value)
  return String(value)
}

export type MetadataNote = 'invalid' | 'protected' | 'drm' | 'unreadable' | 'noMetadata'

// What the Document block says instead of rows, if anything: without
// metadata, a valid unprotected document is one whose content is unreadable.
export function metadataNote(document: Document, metadata: Metadata | null, rows: PropertyRow[]): MetadataNote | null {
  if (!document.valid) return 'invalid'
  // An EPUB has no password: protected means DRM (specs/14-epub.md).
  if (document.protected) return document.format === 'epub' ? 'drm' : 'protected'
  if (metadata === null) return 'unreadable'
  return rows.length === 0 ? 'noMetadata' : null
}
