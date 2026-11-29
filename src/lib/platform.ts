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
