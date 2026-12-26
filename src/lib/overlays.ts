// Whether something opened over the page takes the keyboard: shortcuts of the
// views and of the shell stay quiet meanwhile.
export const dialogOpen = () => document.querySelector('[role="dialog"], [role="alertdialog"]') !== null

export const menuOpen = () => document.querySelector('[role="menu"], [role="listbox"]') !== null

/** Marks the sidebar while it is over the content of a narrow window. */
export const SIDEBAR_OVER = { 'data-sidebar-over': true }

export const sidebarOver = () => document.querySelector('[data-sidebar-over]') !== null
