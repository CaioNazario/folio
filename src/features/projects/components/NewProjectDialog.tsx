import { type SubmitEvent, useId } from 'react'
import { useTranslation } from 'react-i18next'
import { Button } from '@/components/ui/button'
import { Dialog } from '@/components/ui/dialog'
import { Input } from '@/components/ui/input'

type NewProjectDialogProps = {
  open: boolean
  name: string
  /** Why the core refused the last name, in the active language. */
  error: string | null
  onNameChange: (name: string) => void
  onCreate: () => void
  onClose: () => void
}

// The name of a new project (Design/specs/04-home.md, "Ações rápidas").
export function NewProjectDialog({ open, name, error, onNameChange, onCreate, onClose }: NewProjectDialogProps) {
  const { t } = useTranslation()
  const errorId = useId()
  const submit = (event: SubmitEvent<HTMLFormElement>) => {
    event.preventDefault()
    onCreate()
  }
  return (
    <Dialog open={open} onOpenChange={(value) => !value && onClose()} title={t('projects.new.title')} closeLabel={t('projects.new.close')}>
      <form onSubmit={submit} className="flex flex-col gap-3">
        <div className="flex flex-col gap-1.5">
          <Input
            autoFocus
            aria-label={t('projects.new.name')}
            aria-invalid={error !== null}
            aria-describedby={error ? errorId : undefined}
            value={name}
            onChange={(event) => onNameChange(event.target.value)}
          />
          {error && (
            <p id={errorId} role="alert" className="m-0 text-[12px] text-danger">
              {error}
            </p>
          )}
        </div>
        <Button type="submit" className="self-end" disabled={name === ''}>
          {t('projects.new.create')}
        </Button>
      </form>
    </Dialog>
  )
}
