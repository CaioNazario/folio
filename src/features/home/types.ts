import type { DocumentRef } from '@/features/sidebar/types'

export type HomeActions = {
  onConvert: () => void
  onNewProject: () => void
  onOpenDocument: (document: DocumentRef) => void
}
