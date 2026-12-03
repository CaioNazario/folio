import { useTranslation } from 'react-i18next'
import { Button } from '@/components/ui/button'
import { Dialog } from '@/components/ui/dialog'
import { splitHost } from '../externalLink'
import type { ExternalLink } from '../useExternalLink'

// Asks before an external link leaves the app (Design/specs/06-components.md,
// "Diálogo de link externo"): the full address, host highlighted.
export function ExternalLinkDialog({ link }: { link: ExternalLink }) {
  const { t } = useTranslation()
  const { before, host, after } = splitHost(link.url ?? '')
  return (
    <Dialog open={link.url !== null} onOpenChange={(open) => !open && link.cancel()} title={t('document.externalLink.title')} closeLabel={t('document.externalLink.close')}>
      <div className="flex flex-col gap-3">
        <p className="m-0 text-[13px] leading-[1.45] text-tx-3">{t('document.externalLink.body')}</p>
        <p data-testid="external-url" className="m-0 break-all font-mono text-[12px] leading-[1.5] text-tx-8">
          {before}
          <strong className="font-semibold text-tx-1">{host}</strong>
          {after}
        </p>
        <div className="flex justify-end gap-2">
          <Button autoFocus onClick={link.cancel}>
            {t('document.externalLink.cancel')}
          </Button>
          <Button onClick={link.confirm}>{t('document.externalLink.open')}</Button>
        </div>
      </div>
    </Dialog>
  )
}
