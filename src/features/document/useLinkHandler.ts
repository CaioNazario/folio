import { useCallback } from 'react'
import { useTranslation } from 'react-i18next'
import { useToast } from '@/components/ui/toast-context'
import type { DocumentRef } from '@/features/sidebar/types'
import type { LinkTarget } from '@/lib/bindings/LinkTarget'
import { useReportError } from '@/lib/useReportError'
import { followLink, openExternalLink } from './api'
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

// Sends an external link to the backend, which asks the user in a native
// dialog before opening it (specs/07-reader.md, "Links").
function useOpenExternal(documentId: string | null) {
  const { t } = useTranslation()
  const report = useReportError()
  return useCallback(
    (url: string) => {
      if (!documentId) return
      const prompt = {
        title: t('document.externalLink.title'),
        body: t('document.externalLink.body'),
        open: t('document.externalLink.open'),
        cancel: t('document.externalLink.cancel'),
      }
      openExternalLink(documentId, url, prompt).catch(report)
    },
    [documentId, t, report],
  )
}

// Goes where the core said a link leads; External goes to the backend's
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
// (specs/07-reader.md, "Links").
export function useLinkHandler(documentId: string | null, open: (ref: DocumentRef) => void) {
  const report = useReportError()
  const openExternal = useOpenExternal(documentId)
  const follow = useFollowTarget(open, openExternal)
  const onLink = useCallback(
    (href: string) => {
      if (!documentId) return
      followLink(documentId, href).then(follow(href)).catch(report)
    },
    [documentId, follow, report],
  )
  return { onLink }
}
