import { useTranslation } from 'react-i18next'

// The annotations of the book; for now there are none to make.
export function BookAnnotations() {
  const { t } = useTranslation()
  return <p className="m-0 px-3 py-8 text-center text-ui text-tx-8">{t('epub.sidebar.noAnnotations')}</p>
}
