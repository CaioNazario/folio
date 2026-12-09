import type { BridgeError } from '@/lib/bindings/BridgeError'
import type { Format } from '@/lib/bindings/Format'
import type { RelativePath } from '@/lib/bindings/RelativePath'

// View models of the inbox (specs/09-entrada.md), mapped in inboxData.ts.
// Its files have no id: the raw bytes of the name identify them to the core.

export type InboxItem = {
  key: string
  fileName: number[]
  name: string
  format: Format
  valid: boolean
  protected: boolean
  size: number
  modifiedAt: Date
}

/** `missing`: the folder does not exist, and the error says which. */
export type InboxListing =
  | { status: 'loading' }
  | { status: 'ready'; items: InboxItem[] }
  | { status: 'missing'; error: BridgeError }

export type InboxModel = {
  /** The folder as the header shows it, with `~`. */
  dir: string | null
  /** Inside the open workspace: the inbox leaves the sidebar. */
  hidden: boolean
  listing: InboxListing
  changeDir: () => void
}

/** A project or folder the file can go to; `label` is its path by names. */
export type Destination = { key: string; path: RelativePath; label: string }

/** What the user can do with a file of the inbox (specs/09-entrada.md, "Ações"). */
export type InboxActions = {
  onOpen: (item: InboxItem) => void
  onMove: (item: InboxItem, destination: Destination) => void
  onTrash: (item: InboxItem) => void
  onShowInFolder: (item: InboxItem) => void
}
