import type { ReactNode } from 'react'

/** What every template receives: radius and shadow come from who uses the cover. */
export type PageProps = { title: string; section: string | null; className: string }

// The sheet of paper of the templates (Design/v9/specs/04-previas.md).
export function CoverPage({ className, children }: { className: string; children: ReactNode }) {
  return (
    <span className={`block w-full shrink-0 overflow-hidden ${className}`}>
      <svg viewBox="0 0 200 283" className="w-full">
        <rect width="200" height="283" className="fill-cover-paper" />
        {children}
      </svg>
    </span>
  )
}
