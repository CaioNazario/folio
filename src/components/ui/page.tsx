import type { ReactNode } from 'react'

// The content column of the full-page views (Design/specs/02-layout.md,
// "Área principal"): Home, Recentes, Entrada and Lixeira. The narrow margins
// follow the width of the main area, not of the window, hence the container.
// "Up to 680px" includes 680, and max-[…] stops short of its value.
export function Page({ children }: { children: ReactNode }) {
  return (
    <div className="@container">
      <div className="mx-auto w-full max-w-[1180px] px-[34px] pt-[26px] pb-[50px] @max-[681px]:px-4 @max-[681px]:pt-[18px] @max-[681px]:pb-10 android:px-4 android:pt-4 android:pb-8">
        {children}
      </div>
    </div>
  )
}
