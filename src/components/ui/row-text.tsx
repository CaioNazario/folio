import type { ReactNode } from 'react'

// Name and secondary texts of a row of the inbox and of the trash
// (Design/specs/13-lixeira.md). In a narrow content column the secondary texts
// go under the name, so the name never shrinks away.
export function RowText({ name, children }: { name: string; children: ReactNode }) {
  return (
    <span className="flex min-w-0 flex-1 items-center gap-3 @max-[600px]:flex-col @max-[600px]:items-start @max-[600px]:gap-0.5">
      <span className="max-w-full min-w-0 truncate text-ui text-tx-2">{name}</span>
      <span className="contents @max-[600px]:flex @max-[600px]:w-full @max-[600px]:flex-wrap @max-[600px]:gap-x-3">
        {children}
      </span>
    </span>
  )
}
