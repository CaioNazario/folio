import { useCallback } from 'react'
import { useTranslation } from 'react-i18next'
import { useToast } from '@/components/ui/toast-context'
import type { DocumentRef } from '@/features/sidebar/types'
import type { LinkTarget } from '@/lib/bindings/LinkTarget'
import { useReportError } from '@/lib/useReportError'
import { followLink } from './api'
import { useExternalLink, type ExternalLink } from './useExternalLink'
import { scrollToHeading } from './pageScroll'

// Name to show while a linked document opens: the last part of the href.
function linkedName(href: string): string {
  const last = href.split('#')[0].split('/').pop() ?? ''
  try {
    return decodeURIComponent(last)
  } catch {
    return last
  }
}

// Goes where the core said a link leads; External waits for the user's
// confirmation, and Ignored does nothing.
function useFollowTarget(open: (ref: DocumentRef) => void, ask: (url: string) => void) {
  const { t } = useTranslation()
  const { show } = useToast()
  return useCallback(
    (href: string) => (target: LinkTarget) => {
      if (target.kind === 'External') return ask(target.url)
      if (target.kind === 'Document') return open({ id: target.id, name: linkedName(href) })
      if (target.kind === 'Anchor') return scrollToHeading(target.fragment)
      if (target.kind === 'Unsupported') show(t('document.linkUnsupported'), { tone: 'error' })
    },
    [open, ask, show, t],
  )
}

// Follows a link clicked in the document as the core resolves it
// (specs/07-reader.md, "Links"); an external one comes back in `external`,
// for the confirmation dialog.
export function useLinkHandler(documentId: string | null, open: (ref: DocumentRef) => void) {
  const report = useReportError()
  const external: ExternalLink = useExternalLink(documentId)
  const follow = useFollowTarget(open, external.ask)
  const onLink = useCallback(
    (href: string) => {
      if (!documentId) return
      followLink(documentId, href).then(follow(href)).catch(report)
    },
    [documentId, follow, report],
  )
  return { onLink, external }
}
