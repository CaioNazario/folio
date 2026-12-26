import { useTranslation } from 'react-i18next'

// Folio logo (Design/specs/09-assets.md): two offset sheets and the name in
// the reading serif, both in --tx-2.
export function Logo() {
  const { t } = useTranslation()
  return (
    <span role="img" aria-label={t('app.name')} className="flex items-center gap-2.5 text-tx-2">
      <svg viewBox="0 0 48 52" width="20.3" height="22" aria-hidden="true" xmlns="http://www.w3.org/2000/svg">
        <path d="M3 4H22V52H3A3 3 0 0 1 0 49V7A3 3 0 0 1 3 4Z" fill="currentColor" />
        <path d="M26 0H45A3 3 0 0 1 48 3V45A3 3 0 0 1 45 48H26Z" fill="currentColor" />
      </svg>
      <span aria-hidden="true" className="font-default-serif text-[21px] leading-[normal] font-semibold">
        {t('app.name')}
      </span>
    </span>
  )
}
