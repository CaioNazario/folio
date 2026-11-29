import { useState } from 'react'
import { errorMessage, isBridgeError } from '@/lib/i18n/errors'

// A name asked in a dialog and handed to the core, which validates it: a
// refused name shows the core's reason on the field and the dialog stays.
export function useNamePrompt<T>(action: (name: string) => Promise<T>, onDone: (result: T, name: string) => void) {
  const [asking, setAsking] = useState(false)
  const [name, setName] = useState('')
  const [error, setError] = useState<string | null>(null)
  const open = (initial: string, asked: boolean) => {
    setAsking(asked)
    setName(initial)
    setError(null)
  }
  const close = () => open('', false)
  const start = (initial = '') => open(initial, true)
  const refused = (reason: unknown) => (isBridgeError(reason) ? setError(errorMessage(reason)) : console.error(reason))
  const done = (result: T) => {
    close()
    onDone(result, name)
  }
  const submit = () => void action(name).then(done).catch(refused)
  return { asking, name, error, start, setName, submit, close }
}

export type NamePrompt = ReturnType<typeof useNamePrompt>
