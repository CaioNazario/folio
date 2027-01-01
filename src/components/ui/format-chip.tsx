import type { Format } from '@/lib/bindings/Format'
import { FORMAT_COLORS } from './format-colors'

// Format mark (Design/specs/06-components.md, "Marca do formato"): the
// extension in the format's color, with no background. The fixed width keeps
// the names of a list aligned.
export function FormatChip({ format }: { format: Format }) {
  return <span className={`w-10 shrink-0 text-micro leading-[16.8px] font-semibold uppercase ${FORMAT_COLORS[format]}`}>{format}</span>
}
