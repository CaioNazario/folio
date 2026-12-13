import type { ReactNode } from 'react'

// The content column of the full-page views (Design/specs/02-layout.md,
// "Área principal"): Home, Recentes, Entrada and Lixeira. The side and top
// margins grow with the window instead of jumping between two sizes.
export function Page({ children }: { children: ReactNode }) {
  return (
    <div className="mx-auto w-full max-w-[880px] px-[clamp(16px,5vw,40px)] pt-[clamp(24px,7vh,72px)] pb-[clamp(40px,6vh,60px)] drawer:px-4 drawer:pt-6 drawer:pb-10">
      {children}
    </div>
  )
}
