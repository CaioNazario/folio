import { platform } from '@tauri-apps/plugin-os'

// Whether the app runs on Android (Design/specs/12-android.md, "Quando
// vale"). Outside Tauri, as in the tests, the OS plugin is absent: not Android.
export function isAndroid(): boolean {
  try {
    return platform() === 'android'
  } catch {
    return false
  }
}

// The file clipboard and the file manager that the menus hand a file to
// (specs/10-compartilhamento.md). Android has neither yet, so those items do
// not show there (Design/specs/12-android.md, "Fora desta spec"). The trash is
// the Folio's own and shows everywhere (specs/11-lixeira.md).
export const hasSystemFileActions = () => !isAndroid()

// The system folder picker, which the dialog plugin does not have on Android
// (Design/specs/12-android.md, "Escolha do workspace").
export const canPickFolders = () => !isAndroid()
