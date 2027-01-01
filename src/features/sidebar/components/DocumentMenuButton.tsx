import { EllipsisVertical } from 'lucide-react'
import { Button } from '@/components/ui/button'
import { DropdownMenu, DropdownMenuContent, DropdownMenuItem, DropdownMenuTrigger } from '@/components/ui/dropdown-menu'
import { cn } from '@/lib/utils'
import type { DocumentRef } from '../types'
import { DocumentMenuItems } from './DocumentMenuItems'

type DocumentMenuButtonProps = { document: DocumentRef; label: string; className?: string }

// The same menu as the right click, under a button.
export function DocumentMenuButton({ document, label, className }: DocumentMenuButtonProps) {
  return (
    <DropdownMenu modal={false}>
      <DropdownMenuTrigger asChild>
        <Button variant="icon" aria-label={label} title={label} className={cn('[&_svg]:size-[18px]', className)}>
          <EllipsisVertical aria-hidden="true" />
        </Button>
      </DropdownMenuTrigger>
      <DropdownMenuContent className="w-[250px]">
        <DocumentMenuItems document={document} Item={DropdownMenuItem} />
      </DropdownMenuContent>
    </DropdownMenu>
  )
}
