import type { Format } from '@/lib/bindings/Format'

// Each format has its own color (Design/specs/06-components.md); the
// classes are literal so Tailwind generates them.
const COLORS: Record<Format, string> = {
  pdf: 'bg-fmt-pdf/15 text-fmt-pdf',
  docx: 'bg-fmt-docx/15 text-fmt-docx',
  rtf: 'bg-fmt-rtf/15 text-fmt-rtf',
  odt: 'bg-fmt-odt/15 text-fmt-odt',
  xlsx: 'bg-fmt-xlsx/15 text-fmt-xlsx',
  ods: 'bg-fmt-ods/15 text-fmt-ods',
  csv: 'bg-fmt-csv/15 text-fmt-csv',
  epub: 'bg-fmt-epub/15 text-fmt-epub',
  md: 'bg-fmt-md/15 text-fmt-md',
  txt: 'bg-fmt-txt/15 text-fmt-txt',
  jpeg: 'bg-fmt-jpeg/15 text-fmt-jpeg',
  png: 'bg-fmt-png/15 text-fmt-png',
}

// Format chip (Design/specs/06-components.md): the extension in Mono, in
// the format's color over a 15% tint of it.
export function FormatChip({ format }: { format: Format }) {
  return (
    <span
      className={`w-[34px] shrink-0 rounded-7 px-1 py-0.5 text-center font-mono text-micro font-medium uppercase ${COLORS[format]}`}
    >
      {format}
    </span>
  )
}
