import type { Format } from '@/lib/bindings/Format'

// Each format has its own color (Design/specs/06-components.md); the
// classes are literal so Tailwind generates them.
export const FORMAT_COLORS: Record<Format, string> = {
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
