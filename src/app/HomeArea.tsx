import { type ComponentProps, type ContextType } from 'react'
import { Home } from '@/features/home/components/Home'
import { DocumentMenuContext } from '@/features/sidebar/documentMenu'

type HomeAreaProps = ComponentProps<typeof Home> & { documentMenu: ContextType<typeof DocumentMenuContext> }

// The Home with the document menu its items share with the sidebar.
export function HomeArea({ documentMenu, ...home }: HomeAreaProps) {
  return (
    <DocumentMenuContext.Provider value={documentMenu}>
      <Home {...home} />
    </DocumentMenuContext.Provider>
  )
}
