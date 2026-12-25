import type { LucideIcon } from 'lucide-react'
import { Button } from '@/components/ui/button'
import {
  DropdownMenu,
  DropdownMenuContent,
  DropdownMenuRadioGroup,
  DropdownMenuRadioItem,
  DropdownMenuTrigger,
} from '@/components/ui/dropdown-menu'

type PreferenceMenuProps<Value extends string> = {
  label: string
  Icon: LucideIcon
  value: Value
  options: readonly { value: Value; name: string }[]
  onChoose: (value: Value) => void
}

// A button of the sidebar footer's second line (Design/specs/03-sidebar.md,
// 3.4) and its menu, which opens upwards with the current option marked.
export function PreferenceMenu<Value extends string>({ label, Icon, value, options, onChoose }: PreferenceMenuProps<Value>) {
  return (
    <DropdownMenu>
      <DropdownMenuTrigger asChild>
        <Button
          variant="icon"
          title={label}
          aria-label={label}
          className="w-auto flex-1 bg-surf-2 hover:bg-surf-3 active:bg-surf-3 data-[state=open]:bg-surf-2 drawer:h-11 drawer:w-auto"
        >
          <Icon aria-hidden="true" />
        </Button>
      </DropdownMenuTrigger>
      <DropdownMenuContent side="top" className="w-[200px]">
        <DropdownMenuRadioGroup value={value} onValueChange={(next) => onChoose(next as Value)}>
          {options.map((option) => (
            <DropdownMenuRadioItem key={option.value} value={option.value}>
              {option.name}
            </DropdownMenuRadioItem>
          ))}
        </DropdownMenuRadioGroup>
      </DropdownMenuContent>
    </DropdownMenu>
  )
}
