import { isBridgeError } from '@/lib/i18n/errors'

// A table command failed: if the file changed on disk the stage reopens the
// document (specs/12-tabelas.md); anything else is logged and the cells stay empty.
export function reportFailure(error: unknown, onChanged: () => void) {
  if (isBridgeError(error) && error.kind === 'DocumentChanged') onChanged()
  else console.error(error)
}
