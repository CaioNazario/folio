import { type SubmitEvent, useId } from 'react'
import { useHold } from '@/lib/hold'
import { Button } from './button'
import { Dialog } from './dialog'
import { Input } from './input'

type NameDialogProps = {
  open: boolean
  title: string
  /** The field's accessible name. */
  label: string
  submitLabel: string
  closeLabel: string
  name: string
  /** Shown after the field and never edited, such as a file extension. */
  suffix?: string
  /** Why the last name was refused, in the active language. */
  error: string | null
  onNameChange: (name: string) => void
  onSubmit: () => void
  onClose: () => void
}

// A name to type (Design/specs/06-components.md, "Diálogo de nome"): the
// field, the reason a name was refused below it, and the button that sends it.
export function NameDialog({ open, title, label, submitLabel, closeLabel, name, suffix, error, onNameChange, onSubmit, onClose }: NameDialogProps) {
  const errorId = useId()
  useHold(open)
  const submit = (event: SubmitEvent<HTMLFormElement>) => {
    event.preventDefault()
    onSubmit()
  }
  return (
    <Dialog open={open} onOpenChange={(value) => !value && onClose()} title={title} closeLabel={closeLabel}>
      <form onSubmit={submit} className="flex flex-col gap-3">
        <div className="flex flex-col gap-1.5">
          <div className="flex items-center gap-2">
            <Input
              autoFocus
              aria-label={label}
              aria-invalid={error !== null}
              aria-describedby={error ? errorId : undefined}
              value={name}
              onChange={(event) => onNameChange(event.target.value)}
              onFocus={(event) => event.target.select()}
            />
            {suffix && <span className="shrink-0 text-meta text-tx-8">{suffix}</span>}
          </div>
          {error && (
            <p id={errorId} role="alert" className="m-0 text-caption text-danger">
              {error}
            </p>
          )}
        </div>
        <Button type="submit" variant="primary" className="self-end" disabled={name === ''}>
          {submitLabel}
        </Button>
      </form>
    </Dialog>
  )
}
