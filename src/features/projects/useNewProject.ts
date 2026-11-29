import { useState } from 'react'
import { useTranslation } from 'react-i18next'
import { useToast } from '@/components/ui/toast-context'
import { errorMessage, isBridgeError } from '@/lib/i18n/errors'
import { createProject } from './api'

// "Novo projeto" (Design/specs/04-home.md): asks the name and creates the
// project; a name the core refuses shows its reason on the field.
export function useNewProject(onCreated: () => void) {
  const { t } = useTranslation()
  const { show } = useToast()
  const [asking, setAsking] = useState(false)
  const [name, setName] = useState('')
  const [error, setError] = useState<string | null>(null)
  const close = () => {
    setAsking(false)
    setName('')
    setError(null)
  }
  const created = () => {
    close()
    show(t('projects.created', { name }))
    onCreated()
  }
  const refused = (reason: unknown) => (isBridgeError(reason) ? setError(errorMessage(reason)) : console.error(reason))
  const create = () => void createProject(name).then(created).catch(refused)
  return { asking, name, error, start: () => setAsking(true), setName, create, close }
}
