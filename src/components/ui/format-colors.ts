import type { Format } from '@/lib/bindings/Format'

// Each format has its own color (Design/specs/06-components.md); the
// classes are literal so Tailwind generates them.
export const FORMAT_TEXT: Record<Format, string> = {
  pdf: 'text-fmt-pdf',
  docx: 'text-fmt-docx',
  rtf: 'text-fmt-rtf',
  odt: 'text-fmt-odt',
  xlsx: 'text-fmt-xlsx',
  ods: 'text-fmt-ods',
  csv: 'text-fmt-csv',
  epub: 'text-fmt-epub',
  md: 'text-fmt-md',
  txt: 'text-fmt-txt',
  jpeg: 'text-fmt-jpeg',
  png: 'text-fmt-png',
}

export const FORMAT_TINT: Record<Format, string> = {
  pdf: 'bg-fmt-pdf/15',
  docx: 'bg-fmt-docx/15',
  rtf: 'bg-fmt-rtf/15',
  odt: 'bg-fmt-odt/15',
  xlsx: 'bg-fmt-xlsx/15',
  ods: 'bg-fmt-ods/15',
  csv: 'bg-fmt-csv/15',
  epub: 'bg-fmt-epub/15',
  md: 'bg-fmt-md/15',
  txt: 'bg-fmt-txt/15',
  jpeg: 'bg-fmt-jpeg/15',
  png: 'bg-fmt-png/15',
}
