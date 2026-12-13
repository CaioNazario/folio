import type { Format } from '@/lib/bindings/Format'

// Each format has its own color (Design/specs/06-components.md); the
// classes are literal so Tailwind generates them.
const COLORS: Record<Format, string> = {
  pdf: 'bg-fmt-pdf',
  docx: 'bg-fmt-docx',
  rtf: 'bg-fmt-rtf',
  xlsx: 'bg-fmt-xlsx',
  ods: 'bg-fmt-ods',
  csv: 'bg-fmt-csv',
  epub: 'bg-fmt-epub',
  md: 'bg-fmt-md',
  txt: 'bg-fmt-txt',
  jpeg: 'bg-fmt-jpeg',
  png: 'bg-fmt-png',
}

// Format chip (Design/specs/06-components.md): the extension in Mono, on
// the format's color.
export function FormatChip({ format }: { format: Format }) {
  return (
    <span
      className={`w-[34px] shrink-0 rounded-7 px-1 py-0.5 text-center font-mono text-micro font-medium text-on-tint uppercase ${COLORS[format]}`}
    >
      {format}
    </span>
  )
}
