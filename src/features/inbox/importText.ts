import type { TFunction } from 'i18next'
import type { ImportReport } from '@/lib/bindings/ImportReport'

// The toast of an import (specs/09-entrada.md, "Importação"): what came in,
// what was ignored, what had no access and what was already there, in one line.
export function importText(report: ImportReport, destination: string, t: TFunction): string | null {
  const parts: string[] = []
  const imported = report.imported.length
  const already = report.alreadyInWorkspace.length
  if (imported > 0) parts.push(t('import.done', { count: imported, destination }))
  if (report.skipped > 0) parts.push(t('import.skipped', { count: report.skipped }))
  if (report.unreadable > 0) parts.push(t('import.unreadable', { count: report.unreadable }))
  if (already > 0) parts.push(t('import.alreadyInWorkspace', { count: already }))
  return parts.length > 0 ? parts.join(' · ') : null
}
