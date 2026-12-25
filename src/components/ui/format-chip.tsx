import type { Format } from '@/lib/bindings/Format'

// Each format has its own color (Design/specs/06-components.md); the
// classes are literal so Tailwind generates them.
const COLORS: Record<Format, string> = {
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

// Format mark (Design/specs/06-components.md, "Marca do formato"): the
// extension in the format's color, with no background. The fixed width keeps
// the names of a list aligned.
export function FormatChip({ format }: { format: Format }) {
  return <span className={`w-10 shrink-0 text-micro leading-[16.8px] font-semibold uppercase ${COLORS[format]}`}>{format}</span>
}
