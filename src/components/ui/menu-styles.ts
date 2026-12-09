// The look shared by the dropdown and the context menu
// (Design/specs/06-components.md, "Dropdown"). In Android's drawer layout it
// is a bottom sheet with taller items (12-android.md, "Menus em folha
// inferior"); styles.css pins Radix's wrapper to the bottom.

export const MENU_CONTENT =
  'z-40 min-w-[180px] rounded-18 border border-bar bg-pop p-[5px] text-tx-1 shadow-pop outline-none drawer:max-h-[70vh] drawer:w-full drawer:min-w-0 drawer:animate-sheet-in drawer:overflow-y-auto drawer:rounded-b-none drawer:border-b-0 drawer:pb-[calc(5px+env(safe-area-inset-bottom))]'

export const MENU_ITEM =
  'flex cursor-pointer items-center gap-[9px] rounded-12 px-[9px] py-[7px] text-[13px] outline-none select-none focus:bg-hover-3 data-[disabled]:pointer-events-none data-[disabled]:opacity-50 data-[variant=danger]:text-danger drawer:min-h-12 drawer:px-[14px] drawer:py-3 drawer:text-[15px]'
