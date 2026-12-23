import type { Format } from '@/lib/bindings/Format'
import { FORMAT_TEXT, FORMAT_TINT } from './format-colors'

// Format chip (Design/specs/06-components.md): the extension in Mono, in
// the format's color over a 15% tint of it.
export function FormatChip({ format }: { format: Format }) {
  return (
    <span
      className={`w-[34px] shrink-0 rounded-8 px-1 py-0.5 text-center text-micro uppercase tabular-nums ${FORMAT_TINT[format]} ${FORMAT_TEXT[format]}`}
    >
      {format}
    </span>
  )
}
