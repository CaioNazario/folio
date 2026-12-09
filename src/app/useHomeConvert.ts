import type { ConvertRequest } from '@/features/conversion/useConversions'
import { useConvertAction } from '@/features/conversion/useConvertAction'
import { useConvertPicker } from '@/features/conversion/useConvertPicker'
import type { Format } from '@/lib/bindings/Format'

// The Home's "Converter arquivo": the picker finds the document, and the
// conversion goes as from the Reader (a protected one asks its password).
export function useHomeConvert(convert: (request: ConvertRequest) => void) {
  const picker = useConvertPicker()
  const conversion = useConvertAction(picker.picked, convert)
  const choose = (format: Format) => {
    picker.close()
    conversion.onConvert(format)
  }
  return { picker, conversion, choose }
}
