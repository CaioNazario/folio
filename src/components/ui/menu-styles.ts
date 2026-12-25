// The look shared by the dropdown, the context menu and the popover
// (Design/specs/06-components.md, "Dropdown"). In Android's drawer layout it
// is a bottom sheet with taller items (12-android.md, "Menus em folha
// inferior"); styles.css pins Radix's wrapper to the bottom.

export const MENU_CONTENT =
  'z-40 min-w-[180px] rounded-14 border border-bar bg-surf-2 p-[9px] text-ui leading-[21px] text-tx-2 shadow-pop outline-none drawer:max-h-[70vh] drawer:w-full drawer:min-w-0 drawer:animate-sheet-in drawer:overflow-y-auto drawer:rounded-b-none drawer:border-b-0 drawer:pb-[calc(9px+env(safe-area-inset-bottom))]'

export const MENU_ITEM =
  'flex min-h-[38px] cursor-pointer items-center gap-[11px] rounded-8 px-3 py-1 outline-none select-none focus:bg-surf-3 focus-visible:bg-transparent focus-visible:hover:bg-surf-3 focus-visible:outline-solid focus-visible:outline-2 focus-visible:outline-offset-2 focus-visible:outline-link data-[disabled]:pointer-events-none data-[disabled]:opacity-50 [&_svg]:pointer-events-none [&_svg]:shrink-0 drawer:min-h-12 drawer:px-3.5 drawer:py-3'

/** Where a menu opens: below its anchor, kept clear of the window's sides. */
export const MENU_PLACEMENT = {
  align: 'start',
  sideOffset: 8,
  collisionPadding: { left: 10, right: 12 },
} as const
