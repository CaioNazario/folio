import type { ReactNode } from 'react'
import { hasSystemFileActions } from '@/lib/platform'
import { ShowInFolderButton } from './ShowInFolderButton'

// The "Mostrar na pasta" button, or nothing where the system has no file manager.
export const showInFolderAction = (onClick: () => void): ReactNode =>
  hasSystemFileActions() ? <ShowInFolderButton onClick={onClick} /> : null
